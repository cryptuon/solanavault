"""Refresh the offline RPC fixtures manually from finalized mainnet history."""
import gzip
import json
import subprocess
from pathlib import Path

URL = "https://api.mainnet-beta.solana.com"


def capture(slot, method, key, encoding):
    options = {"encoding": encoding, "maxSupportedTransactionVersion": 1}
    if method == "getBlock":
        options["transactionDetails"] = "full"
    request = {"jsonrpc": "2.0", "id": 1, "method": method, "params": [key, options]}
    path = Path(__file__).with_name(f"{slot}-{method}-{encoding}.json.gz")
    print(path, flush=True)
    raw = subprocess.check_output([
        "curl", "-fsS", "--retry", "4", "--max-time", "90", URL,
        "-H", "Content-Type: application/json", "-d", json.dumps(request),
    ])
    response = json.loads(raw)
    if response.get("result") is None:
        raise ValueError(response)
    path.write_bytes(gzip.compress(raw, mtime=0))
    return response["result"]


for slot in range(484988600, 484988605):
    block = capture(slot, "getBlock", slot, "json")
    capture(slot, "getBlock", slot, "base64")
    signature = block["transactions"][0]["transaction"]["signatures"][0]
    for encoding in ("json", "base64"):
        capture(slot, "getTransaction", signature, encoding)
