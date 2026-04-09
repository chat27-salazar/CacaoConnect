import { isConnected, getPublicKey } from "@stellar/freighter-api";

async function connectWallet() {
    if (await isConnected()) {
        const publicKey = await getPublicKey();
        console.log("Connected as:", publicKey);
        // Display the shortened address in your UI (e.g., GABC...XYZ)
        return publicKey;
    } else {
        alert("Please install the Freighter browser extension!");
    }
}