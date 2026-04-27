## Near SC extract

Extract guardians set info (guardians addresses + index + expiration time) from Near wormhole contract
Data is written into `guardians.json`

### Run mainnet

* `cargo run`

### Run testnet

* `cargo run -- --rpc-url https://rpc.testnet.near.org --contract-id wormhole.wormhole.testnet`

Note:
* contract code:
  * https://github.com/pyth-network/wormhole/blob/main/near/contracts/wormhole/src/lib.rs
* contract id from:
  * https://github.com/pyth-network/wormhole/blob/main/near/mainnet_deploy.ts
  * https://github.com/pyth-network/wormhole/blob/main/near/devnet_deploy.ts
