use flate2::read::GzDecoder;
use serde_json::{json, Value};
use std::{fs::File, sync::Arc};
use tokio::sync::Mutex;

#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../src/main.rs"]
mod proxy;

const SLOTS: std::ops::RangeInclusive<u64> = 484988600..=484988604;

fn golden(slot: u64, method: &str, encoding: &str) -> Value {
    let path = format!(
        "{}/../../test-data/rpc/{slot}-{method}-{encoding}.json.gz",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_reader(GzDecoder::new(file)).unwrap()
}

#[test]
fn captures_agree_across_methods_and_encodings() {
    for slot in SLOTS {
        let mut json_block = golden(slot, "getBlock", "json");
        let mut binary_block = golden(slot, "getBlock", "base64");
        for (encoding, block) in [("json", &mut json_block), ("base64", &mut binary_block)] {
            let tx = golden(slot, "getTransaction", encoding);
            assert_eq!(tx["result"]["slot"], slot);
            assert_eq!(tx["result"]["transactionIndex"], 0);
            assert_eq!(tx["result"]["blockTime"], block["result"]["blockTime"]);
            let entries = block["result"]["transactions"].as_array_mut().unwrap();
            for key in ["transaction", "meta", "version"] {
                assert_eq!(tx["result"][key], entries[0][key]);
            }
            for entry in entries {
                let wire = entry["transaction"].take();
                if encoding == "json" {
                    assert!(wire["signatures"][0].is_string());
                    assert!(wire["message"].is_object());
                } else {
                    assert!(wire[0].is_string());
                    assert_eq!(wire[1], "base64");
                }
            }
        }
        assert!(
            json_block == binary_block,
            "metadata differs at slot {slot}"
        );
    }
}

async fn request(slot: u64, method: &str, encoding: &str) -> Value {
    let block = golden(slot, "getBlock", "json");
    let mut network = proxy::VaultNetwork::new();
    network
        .compression_workflow
        .process_block(slot, &serde_json::to_vec(&block["result"]).unwrap())
        .await
        .unwrap();
    let route = proxy::rpc_route(Arc::new(Mutex::new(network)));

    let mut options = json!({"encoding": encoding, "maxSupportedTransactionVersion": 1});
    let key = if method == "getBlock" {
        options["transactionDetails"] = json!("full");
        json!(slot)
    } else {
        block["result"]["transactions"][0]["transaction"]["signatures"][0].clone()
    };
    let response = warp::test::request()
        .method("POST")
        .path("/rpc")
        .json(&json!({"jsonrpc":"2.0", "id":1, "method":method, "params":[key, options]}))
        .reply(&route)
        .await;
    assert_eq!(response.status(), 200);
    serde_json::from_slice(response.body()).unwrap()
}

#[tokio::test]
async fn get_block_handles_slots_above_the_demo_tip() {
    let response = request(*SLOTS.start(), "getBlock", "json").await;
    assert!(response["result"]["blockhash"].is_string());
}

async fn compare(method: &str, encoding: &str) {
    for slot in SLOTS {
        let actual = request(slot, method, encoding).await;
        let expected = golden(slot, method, encoding);
        assert!(
            actual == expected,
            "{method} {encoding} differs at slot {slot}"
        );
    }
}

#[tokio::test]
#[ignore = "https://github.com/cryptuon/solanavault/issues/6"]
async fn get_block_json() {
    compare("getBlock", "json").await;
}

#[tokio::test]
#[ignore = "https://github.com/cryptuon/solanavault/issues/6"]
async fn get_block_base64() {
    compare("getBlock", "base64").await;
}

#[tokio::test]
#[ignore = "https://github.com/cryptuon/solanavault/issues/6"]
async fn get_transaction_json() {
    compare("getTransaction", "json").await;
}

#[tokio::test]
#[ignore = "https://github.com/cryptuon/solanavault/issues/6"]
async fn get_transaction_base64() {
    compare("getTransaction", "base64").await;
}
