## Pyth fetch & validate 

Fetch pyth price feed from Hermes API (Rest) then parse and validate the payload

### Run

* Setup: 
  * Extract the list of signers from Near contract (mainnet)
    * `cd ../near_sc_extract && cargo run`
* Run (fetch from Hermes API)
* `cargo run -- fetch`
  * or `target/debug/pyth_fetch_validate fetch`

* Avoid fetching the API (read a json file created when doing a `fetch`)
* `cargo run -- read`
