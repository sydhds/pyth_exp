import { createWalletClient, http, parseEther } from "viem";
import { privateKeyToAccount } from "viem/accounts";
import {
    // optimismSepolia,
    sepolia
} from "viem/chains";
import { HermesClient } from "@pythnetwork/hermes-client";
import { getContract } from "viem";

console.log("Hello");

export const abi = [
    {
        type: "constructor",
        inputs: [
            {
                name: "_pyth",
                type: "address",
                internalType: "address",
            },
            {
                name: "_ethUsdPriceId",
                type: "bytes32",
                internalType: "bytes32",
            },
        ],
        stateMutability: "nonpayable",
    },
    {
        type: "function",
        name: "mint",
        inputs: [],
        outputs: [],
        stateMutability: "payable",
    },
    {
        type: "function",
        name: "updateAndMint",
        inputs: [
            {
                name: "pythPriceUpdate",
                type: "bytes[]",
                internalType: "bytes[]",
            },
        ],
        outputs: [],
        stateMutability: "payable",
    },
    {
        type: "error",
        name: "InsufficientFee",
        inputs: [],
    },
] as const;

async function run() {

    console.log("Running Mint NFT");
    const account = privateKeyToAccount(process.env["PRIVATE_KEY"] as any);
    const client = createWalletClient({
        account,
        chain: sepolia,
        // transport: http(), // Use default SEPOLIA rpc url (shared by many devs)
        transport: http(process.env["RPC_URL"]),
    });
    // console.log("Created wallet client", client);
    console.log("Created wallet client...");
    const contract = getContract({
        address: process.env["DEPLOYMENT_ADDRESS"] as any,
        abi: abi,
        client,
    });
    console.log("Got contract...");
    const connection = new HermesClient("https://hermes.pyth.network");
    const priceIds = [process.env["ETH_USD_ID"] as string];
    const priceFeedUpdateData = await connection.getLatestPriceUpdates(priceIds);
    console.log("Retrieved Pyth price update:");
    console.log(priceFeedUpdateData);
    const hash = await contract.write.updateAndMint(
        [[`0x${priceFeedUpdateData.binary.data[0]}`]] as any,
        { value: parseEther("0.0005") },
    );
    console.log("Transaction hash:");
    console.log(hash);
}

console.log("Run...");
run();
