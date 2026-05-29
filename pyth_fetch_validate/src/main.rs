mod state;
mod byte_utils;

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::str::FromStr;
use std::time::SystemTime;
use anyhow::{anyhow, Context};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Keccak256};
use k256::ecdsa::{VerifyingKey, Signature, RecoveryId};
use url::Url;

// Pyth
use pythnet_sdk::{
    wire::{
        from_slice, PrefixedVec,
        v1::{AccumulatorUpdateData, Proof, PYTHNET_ACCUMULATOR_UPDATE_MAGIC}
    },
    wire::v1::{MerklePriceUpdate, WormholeMessage, WormholePayload},
    accumulators::merkle::MerkleRoot,
    hashers::keccak256_160::Keccak160,
    messages::Message
};
// internal
use crate::byte_utils::ByteUtils;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    let args = Args::parse();

    println!("Reading guardians json file: {}...", args.guardians_json);
    let guardians: HashMap<u32, GuardianSetInfo> = serde_json::from_reader(std::fs::File::open(args.guardians_json)?)?;

    let price_latest = match args.command {
        Commands::Fetch => {

            let filter = PriceLatestFilter {
                ids: args.price_feed,
            };
            let hermes_url = Url::from_str("https://hermes.pyth.network")?;
            let price_latest_url = hermes_url.join("/v2/updates/price/latest")?;

            let client = reqwest::Client::new();
            println!("Fetching from {:?}", price_latest_url);
            let price_latest_res = client
                .get(price_latest_url.as_str())
                .query(&filter)
                .send()
                .await?;
            println!("DONE.");
            let price_latest: PriceUpdate = price_latest_res.json().await?;
            println!("price_latest: {:#?}", price_latest);

            let fs = std::fs::File::create(args.price_json)?;
            serde_json::to_writer_pretty(fs, &price_latest)?;

            price_latest
        }
        Commands::Read => {
            let price_latest: PriceUpdate = serde_json::from_reader(std::fs::File::open(args.price_json)?)?;
            println!("price_latest: {:#?}", price_latest);
            price_latest
        }
    };

    let bytes = &*hex::decode(price_latest.binary.data[0].as_str())?;
    let cursor = &mut Cursor::new(bytes);
    let mut header = [0u8; 4];
    cursor.clone().read_exact(&mut header)?;


    println!("header: {:?}", header);

    if &header == PYTHNET_ACCUMULATOR_UPDATE_MAGIC {
        println!("accumulator update magic: {:?}", PYTHNET_ACCUMULATOR_UPDATE_MAGIC);

        let update_data =
            AccumulatorUpdateData::try_from_slice(&cursor.clone().into_inner()).unwrap();

        // println!("update_data: {:?}", update_data);
        // println!("###");

        match update_data.proof {
            Proof::WormholeMerkle { vaa, updates } => {
                parse_and_validate_vaa(vaa.clone(), &guardians).context("Validate vaa")?;
                validate_merkle_proof(vaa, updates).context("Validate merkle proof")?;
            }
        }
    } else {
        return Err(anyhow!("Invalid header: {:?}", header));
    }

    Ok(())
}

// Cli args

#[derive(Parser, Debug)]
#[command(name = "pyth_fetch_validate")]
#[command(version = "1.0")]
#[command(about = "Dev utilities", long_about = None)]
pub struct Args {
    #[arg(long = "hermes-url", default_value = "https://hermes.pyth.network")]
    pub hermes_url: String,
    // default value: ETH-USD price feed
    #[arg(short, long = "price-feed", default_value = "0xff61491a931112ddf1bd8147cd1b641375f79f5825126d665480874634fd0ace")]
    pub price_feed: String,
    #[arg(long = "price-json", default_value = "price_latest.json")]
    pub price_json: String,
    #[arg(short, long = "guardians-json", default_value = "../near_sc_extract/guardians.json")]
    pub guardians_json: String,


    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Fetch, // Fetch from Hermes API - write result into args.price-json
    Read,  // Read json file written by Fetch
}

// Filter for Hermes API

#[derive(Debug, Serialize)]
struct PriceLatestFilter {
    #[serde(rename = "ids[]")]
    ids: String,
}

// PriceUpdate struct (return from Pyth price latest REST API - Hermes API)

#[derive(Debug, Serialize, Deserialize)]
struct PriceUpdate {
    binary: BinaryUpdate,
    parsed: Vec<ParsedPriceUpdate> // TODO: Should be an Vec<Option<...>> or a Option<Vec<...>>?
}

#[derive(Debug, Serialize, Deserialize)]
struct BinaryUpdate {
    data: Vec<String>,
    encoding: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ParsedPriceUpdate {
    ema_price: RpcPrice,
    id: String, // RrcPriceIdentifier,
    metadata: RpcPriceFeedMetadataV2,
    price: RpcPrice,
}

#[derive(Debug, Serialize, Deserialize)]
struct RpcPrice {
    conf: String,
    expo: i32,
    price: String,
    publish_time: i64,
}

#[derive(Debug, Serialize, Deserialize)]
struct RpcPriceFeedMetadataV2 {
    prev_publish_time: i64,
    proof_available_time: i64,
    slot: i64,
}

// From Wormhole SC contract

#[derive(Debug, Serialize, Deserialize)]
pub struct GuardianSetInfo {
    pub addresses:       Vec<GuardianAddress>,
    pub expiration_time: u64, // Guardian set expiration time
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuardianAddress {
    pub bytes: Vec<u8>,
}

fn parse_and_validate_vaa(vaa_: PrefixedVec<u16, u8>, guardians: &HashMap<u32, GuardianSetInfo>) -> anyhow::Result<()> {

    let vaa = state::ParsedVAA::parse(vaa_.as_ref());
    if vaa.version != 1 {
        return Err(anyhow!("Invalid vaa version"));
    }

    // let guardian_set = guardians.get(&6).expect("Invalid guardian set");
    let now = Utc::now();
    // Note: guardians_set filtering (get the first non-expired guardian set)
    //       + this works because the last index has always an expiration_time of 0
    let guardian_set = guardians
        .into_iter()
        .filter(|(_, set_info)| set_info.expiration_time == 0 || set_info.expiration_time > now.timestamp_nanos_opt().unwrap() as u64)
        .last()
        .unwrap().1;

    println!("vaa len signers: {}", vaa.len_signers);

    // Let's calculate the digest that we are comparing against
    let mut pos =
        state::ParsedVAA::HEADER_LEN + (vaa.len_signers * state::ParsedVAA::SIGNATURE_LEN); //  SIGNATURE_LEN: usize = 66;

    let p1 = {
        let mut hasher = Keccak256::default();
        hasher.update(&vaa_.as_ref()[pos..]);
        hasher.finalize().to_vec()
    };

    let digest = {
        let mut hasher = Keccak256::default();
        hasher.update(&p1);
        hasher.finalize().to_vec()
    };

    println!("Digest keccak256 done");

    let data = vaa_.as_ref().as_slice(); // .iter().as_slice();
    let mut last_index: i32 = -1;
    pos = state::ParsedVAA::HEADER_LEN;

    for _ in 0..vaa.len_signers {
        // which guardian signature is this?
        let index = data.get_u8(pos) as i32;
        println!("index: {}", index);

        // We can't go backwards or use the same guardian over again
        if index <= last_index {
            return Err(anyhow!("Wrong guardian index order"));
        }
        last_index = index;
        pos += 1; // walk forward
        // Grab the whole signature
        let signature = &data[(pos)..(pos + state::ParsedVAA::SIG_DATA_LEN)]; // SIG_DATA_LEN: usize = 64;
        println!("signature len: {:?}", signature.len());

        pos += state::ParsedVAA::SIG_DATA_LEN; // SIG_DATA_LEN: usize = 64;
        let recovery = data.get_u8(pos);

        // let v = env::ecrecover(&digest, signature, recovery, true).expect("cannot recover key");
        let v = {
            let recovery_id = RecoveryId::from_byte(recovery).expect("Invalid recovery ID");
            println!("recovery id: {:?} - {:?}", recovery_id, recovery);
            let sig = Signature::from_slice(signature).expect("Invalid signature");
            println!("signature: {:?}", sig);
            let recovered_public_key = VerifyingKey::recover_from_prehash(&digest, &sig, recovery_id)
                .expect("Failed to recover key");
            recovered_public_key
        };
        // let k = &env::keccak256(&v)[12..32];
        let k_ = {
            let mut hasher = Keccak256::default();

            // to_sec1_bytes returns the uncompressed public key (65 bytes long)
            // with byte 0 (0x04): prefix for uncompressed key
            // ecrecover return a 64 bytes array (so without the prefix key)
            // by using to_encoded_point(false) we ensure we got an uncompressed public key
            // hasher.update(&v.to_sec1_bytes());
            let encoded_point = v.to_encoded_point(false);
            hasher.update(&encoded_point.as_bytes()[1..]);

            hasher.finalize().to_vec()
        };
        let k = &k_.as_slice()[12..32];

        println!("guardian index: {}", index);
        let key = guardian_set.addresses.get(index as usize).unwrap();
        if k != key.bytes {

            println!("Sgnature_error: {:?} != {:?}",
                     &k,
                     &key.bytes,
            );


            return Err(anyhow!("Guardian signature error"));
        } else {
            println!("== Guardian signature OK ==");
        }

        pos += 1;
    }

    Ok(())
}

fn validate_merkle_proof(vaa_: PrefixedVec<u16, u8>, updates: Vec<MerklePriceUpdate>) -> anyhow::Result<()> {

    let vaa = state::ParsedVAA::parse(vaa_.as_ref());
    if vaa.version != 1 {
        return Err(anyhow!("Invalid vaa version"));
    }

    let message = WormholeMessage::try_from_bytes(vaa.payload)?;
    let root: MerkleRoot<Keccak160> = MerkleRoot::new(match message.payload {
        WormholePayload::Merkle(merkle_root) => merkle_root.root,
    });

    println!("root: {:?}", root);

    for update in updates {
        let message_vec = Vec::from(update.message);
        if !root.check(update.proof, &message_vec) {
            return Err(anyhow!("Invalid merkle proof"))?;
        }

        let msg = from_slice::<byteorder::BE, Message>(&message_vec)
            .map_err(|e| anyhow!(format!("Invalid accumulator message: {}", e)))?;

        match msg {
            Message::PriceFeedMessage(price_feed_message) => {
                println!("Price feed message: {:?}", price_feed_message);
            }
            _ => { return Err(anyhow!("Invalid message type"))?; }
        }
    }

    Ok(())
}