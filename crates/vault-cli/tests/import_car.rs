use std::{path::Path, process::Command};
use vault_core::storage::StorageNode;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

#[tokio::test]
async fn restores_mainnet_get_block_from_disk() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vault-cli"))
        .args(["import-car", "--car"])
        .arg(Path::new(FIXTURES).join("epoch-0.car"))
        .args(["--from-slot", "1", "--to-slot", "3", "--data-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(report.contains("blocks imported=3 skipped slots=0"));
    let mut node =
        StorageNode::new_with_data_dir("test".into(), String::new(), u64::MAX, dir.path().into());
    node.initialize().await.unwrap();
    assert_eq!(node.block_index.len(), 3);
    let mut raw = 0;
    let mut stored = 0;
    for slot in 1..=3 {
        let bytes = node.retrieve_block(slot).await.unwrap();
        let response = std::fs::read(Path::new(FIXTURES).join(format!("rpc{slot}"))).unwrap();
        let expected: serde_json::Value = serde_json::from_slice(&response).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&expected["result"]).unwrap());
        raw += bytes.len();
        stored += node.block_index[&slot].file_path.metadata().unwrap().len();
    }
    assert!(report.contains(&format!("raw bytes={raw} stored bytes={stored} elapsed=")));
}

#[tokio::test]
async fn restores_recent_metadata_and_rewards() {
    let dir = tempfile::tempdir().unwrap();
    let parent = "J3wRkTj41KRF3P6MqXD7pDsvrELaC8KUf8JXUZ1QQKEu";
    let output = Command::new(env!("CARGO_BIN_EXE_vault-cli"))
        .args(["import-car", "--car"])
        .arg(Path::new(FIXTURES).join("epoch-950.car"))
        .args(["--previous-blockhash", parent, "--data-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut node =
        StorageNode::new_with_data_dir("test".into(), String::new(), u64::MAX, dir.path().into());
    node.initialize().await.unwrap();
    let bytes = node.retrieve_block(410400000).await.unwrap();
    let block: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(block["previousBlockhash"], parent);
    assert_eq!(
        block["blockhash"],
        "Ec248wUU6MWJrTDjN7WoNsPwFtw5JpHLSo5Pujkmod7L"
    );
    assert_eq!(block["blockTime"], 1775081453);
    assert_eq!(block["blockHeight"], 388500382);
    assert_eq!(block["numRewardPartitions"], 307);
    assert_eq!(block["rewards"].as_array().unwrap().len(), 794);
    assert_eq!(block["transactions"].as_array().unwrap().len(), 64);
    assert_eq!(block["transactions"][0]["meta"]["costUnits"], 3428);
    assert_eq!(
        block["transactions"][0]["meta"]["computeUnitsConsumed"],
        2100
    );
}

#[test]
fn stops_at_upper_bound_and_preserves_completed_blocks_on_error() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("truncated.car");
    let bytes = include_bytes!("fixtures/epoch-0.car");
    std::fs::write(&input, &bytes[..bytes.len() - 1]).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_vault-cli"));
    command
        .args(["import-car", "--car"])
        .arg(input)
        .args(["--from-slot", "1", "--data-dir"])
        .arg(dir.path());
    let first = command.output().unwrap();
    assert!(!first.status.success());
    let retry = command.args(["--to-slot", "2"]).output().unwrap();
    assert!(retry.status.success());
    assert!(String::from_utf8(retry.stdout)
        .unwrap()
        .contains("blocks imported=0 skipped slots=2 raw bytes=0 stored bytes=0"));
}
