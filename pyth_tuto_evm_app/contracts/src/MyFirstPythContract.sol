// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import { console2 } from "forge-std/Test.sol";
import "@pythnetwork/pyth-sdk-solidity/IPyth.sol";

contract MyFirstPythContract {
    IPyth pyth;
    bytes32 ethUsdPriceId;

    // Error raised if the payment is not sufficient
    error InsufficientFee();

    constructor(address _pyth, bytes32 _ethUsdPriceId) {
        pyth = IPyth(_pyth);
        ethUsdPriceId = _ethUsdPriceId;
    }

    function mint() public payable {

        // Fetch price from Pyth
        PythStructs.Price memory price = pyth.getPriceNoOlderThan(
            ethUsdPriceId,
            60
        );

        // Code assumes that 10^18 Wei == 1 Eth - in some networks (Hedera) the decimal places are different
        uint ethPrice18Decimals = (uint(uint64(price.price)) * (10 ** 18)) /
            (10 ** uint8(uint32(-1 * price.expo)));
        uint oneDollarInWei = ((10 ** 18) * (10 ** 18)) / ethPrice18Decimals;
        console2.log("required payment in wei");
        console2.log(oneDollarInWei);
        console2.log("msg value: ", msg.value);

        if (msg.value >= oneDollarInWei) {
            // User paid enough money.
            // TODO: mint the NFT here
            console2.log("Minting the NFT...");
            console2.log("Minting the NFT DONE");
        } else {
            console2.log("Insufficient fee here...");
            revert InsufficientFee();
        }
    }

    function updateAndMint(bytes[] calldata pythPriceUpdate) external payable {
        uint updateFee = pyth.getUpdateFee(pythPriceUpdate);
        pyth.updatePriceFeeds{ value: updateFee }(pythPriceUpdate);
        mint();
    }

}
