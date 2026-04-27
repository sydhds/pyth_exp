## Pyth first contract

### Dev

* Build the contract:
  * `forge build`
* Run unit tests:
  * `forge test -vvv` 

### Deploy on Sepolia

* `cast wallet new`
  * ```Successfully created new keypair.
    Address:     0x6F41b93a7D0DbfF43821d30b68fEb710D58c52B5
    Private key: 0x25494828caacfa8324fdc0fdad9ce55fdbe7eee9a6258f31f6f80795f88a7bfe``` 
* `export ADDRESS=0x6F41b93a7D0DbfF43821d30b68fEb710D58c52B5`
* `export PRIVATE_KEY=0x25494828caacfa8324fdc0fdad9ce55fdbe7eee9a6258f31f6f80795f88a7bfe`
* `export RPC_URL="__RPC_URL_FROM_ALCHEMY__"`
* Get Eth from a faucet, ex: https://cloud.google.com/application/web3/faucet/ethereum/sepolia
* `cast balance $ADDRESS -r $RPC_URL -e`
* `export PYTH_SEPOLIA_ADDRESS=0xDd24F84d36BF92C65F92307595335bdFab5Bbd21`
* `export ETH_USD_ID=0xff61491a931112ddf1bd8147cd1b641375f79f5825126d665480874634fd0ace`
  * Search for `ETH/USD` in this page: https://docs.pyth.network/price-feeds/core/price-feeds/price-feed-ids
* ```forge create src/MyFirstPythContract.sol:MyFirstPythContract \
  --private-key $PRIVATE_KEY \
  --rpc-url $RPC_URL \
  --broadcast \
  --constructor-args $PYTH_SEPOLIA_ADDRESS $ETH_USD_ID```
* `export DEPLOYMENT_ADDRESS=_DEPLOYED_ADDR_`
* `curl -s "https://hermes.pyth.network/v2/updates/price/latest?&ids[]=$ETH_USD_ID" | jq -r ".binary.data[0]" > price_update.txt`
  * Then ```cast send --private-key $PRIVATE_KEY --rpc-url $RPC_URL -j 1 --value 0.0005ether $DEPLOYMENT_ADDRESS "updateAndMint(bytes[])" [0x`cat price_update.txt`]```
    * If there is an error message like: `... data: "0x19abf40e": StalePrice` -> rerun the curl and cast send command

* Generate the interface to our contract:
  * `forge inspect MyFirstPythContract abi`

## Foundry

**Foundry is a blazing fast, portable and modular toolkit for Ethereum application development written in Rust.**

Foundry consists of:

- **Forge**: Ethereum testing framework (like Truffle, Hardhat and DappTools).
- **Cast**: Swiss army knife for interacting with EVM smart contracts, sending transactions and getting chain data.
- **Anvil**: Local Ethereum node, akin to Ganache, Hardhat Network.
- **Chisel**: Fast, utilitarian, and verbose solidity REPL.

## Documentation

https://book.getfoundry.sh/

## Usage

### Build

```shell
$ forge build
```

### Test

```shell
$ forge test
```

### Format

```shell
$ forge fmt
```

### Gas Snapshots

```shell
$ forge snapshot
```

### Anvil

```shell
$ anvil
```

### Deploy

```shell
$ forge script script/Counter.s.sol:CounterScript --rpc-url <your_rpc_url> --private-key <your_private_key>
```

### Cast

```shell
$ cast <subcommand>
```

### Help

```shell
$ forge --help
$ anvil --help
$ cast --help
```
