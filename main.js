// USING CDN LINKS TO BYPASS NPM ERRORS
import { isConnected, getPublicKey, signTransaction } from "https://esm.sh/@stellar/freighter-api@2.0.0";
import * as StellarSdk from "https://esm.sh/@stellar/stellar-sdk@11.3.0";

// 1. CONTRACT CONFIGURATION
const CONTRACT_ID = "CABKS66QA74AFDRO77AHIZYZPHZAF3K77PBTTVCHRCSKPG3UPSSVJQLK";
const RPC_URL = "https://soroban-testnet.stellar.org";
const NETWORK_PASSPHRASE = "Test SDF Network ; September 2015";
const server = new StellarSdk.rpc.Server(RPC_URL);

let userAddress = null;

// 2. UI ELEMENTS
// These IDs must match your index.html exactly
window.onload = () => {
    const connectBtn = document.getElementById('connect-wallet');
    const releaseBtn = document.getElementById('release-btn');
    const statusDiv = document.getElementById('status');
    const farmerInput = document.getElementById('farmer-address');

    // --- CONNECT WALLET LOGIC ---
    connectBtn.onclick = async () => {
        console.log("Attempting to connect to Freighter...");
        try {
            if (await isConnected()) {
                userAddress = await getPublicKey();
                statusDiv.innerText = `Connected: ${userAddress.slice(0, 4)}...${userAddress.slice(-4)}`;
                statusDiv.classList.add("bg-green-100", "text-green-800");
                console.log("Connected Successfully:", userAddress);
            } else {
                alert("Freighter Wallet not found. Please install the extension.");
            }
        } catch (err) {
            console.error("Connection Error:", err);
            statusDiv.innerText = "Connection Failed";
        }
    };

    // --- CONFIRM DELIVERY (ESCROW RELEASE) LOGIC ---
    releaseBtn.onclick = async () => {
        const farmerAddress = farmerInput.value;
        if (!userAddress) {
            alert("Please connect your wallet first!");
            return;
        }
        if (!farmerAddress) {
            alert("Please enter the Farmer's Address.");
            return;
        }

        statusDiv.innerText = "Processing Transaction...";

        try {
            // Fetch account info from network
            const account = await server.getAccount(userAddress);
            const contract = new StellarSdk.Contract(CONTRACT_ID);

            // Build the transaction
            const tx = new StellarSdk.TransactionBuilder(account, {
                fee: "1000",
                networkPassphrase: NETWORK_PASSPHRASE
            })
            .addOperation(
                contract.call("confirm_delivery", 
                    new StellarSdk.Address(userAddress).toScVal(), 
                    new StellarSdk.Address(farmerAddress).toScVal()
                )
            )
            .setTimeout(30)
            .build();

            // Sign with Freighter
            const signedXDR = await signTransaction(tx.toXDR(), { network: "TESTNET" });
            
            // Submit to network
            const result = await server.sendTransaction(StellarSdk.TransactionBuilder.fromXDR(signedXDR, NETWORK_PASSPHRASE));
            
            if (result.status === "PENDING" || result.status === "SUCCESS") {
                alert("Success! Payment released to the farmer.");
                statusDiv.innerText = "Transaction Complete!";
            }
        } catch (err) {
            console.error("Transaction Failed:", err);
            statusDiv.innerText = "Transaction Error. Check Console.";
            alert("Error: " + err.message);
        }
    };
};