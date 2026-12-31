//! Old Faithful CARv1 records are written children first, ending each slot
//! with a Block. Resolve links in ledger order, independent of record order.
use anyhow::{bail, ensure, Context, Result};
use prost::Message;
use serde::{de::IgnoredAny, Deserialize};
use serde_bytes::ByteBuf;
use serde_json::{json, Value};
use solana_sdk::{hash::Hash, transaction::VersionedTransaction};
use solana_storage_proto::{convert::generated, StoredTransactionStatusMeta};
use solana_transaction_status::{
    Reward, TransactionWithStatusMeta, UiTransactionEncoding, VersionedTransactionWithStatusMeta,
};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    time::Instant,
};
use vault_core::storage::StorageNode;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    car: String,
    #[arg(long)]
    data_dir: PathBuf,
    /// First slot to store (inclusive)
    #[arg(long)]
    from_slot: Option<u64>,
    /// Last slot to store (inclusive)
    #[arg(long)]
    to_slot: Option<u64>,
    /// Parent hash for the first block in the archive, if not stored locally
    #[arg(long)]
    previous_blockhash: Option<Hash>,
}

#[derive(Deserialize)]
struct Header {
    version: u64,
    roots: Vec<ByteBuf>,
}

// Tuple positions follow rpcpool/yellowstone-faithful/ipld/ipldbindcode.
type Link = ByteBuf;
#[derive(Deserialize)]
struct Frame(
    u8,
    Option<i128>,
    Option<usize>,
    Option<usize>,
    ByteBuf,
    #[serde(default)] Option<Vec<Link>>,
);
#[derive(Deserialize)]
struct Transaction(u8, Frame, Frame, u64, #[serde(default)] Option<usize>);
#[derive(Deserialize)]
struct Entry(u8, IgnoredAny, ByteBuf, Vec<Link>);

#[derive(Deserialize)]
struct SlotMeta {
    parent: u64,
    time: i64,
    #[serde(default)]
    height: Option<u64>,
    #[serde(default)]
    _markers: Option<IgnoredAny>,
    #[serde(default)]
    _block_id: Option<ByteBuf>,
}

#[derive(Deserialize)]
struct Block {
    _kind: u8,
    slot: u64,
    _shredding: IgnoredAny,
    entries: Vec<Link>,
    meta: SlotMeta,
    rewards: Link,
}

type Nodes = HashMap<Vec<u8>, Vec<u8>>;

fn section(reader: &mut impl Read) -> Result<Vec<u8>> {
    let mut len = 0;
    for shift in (0..35).step_by(7) {
        let mut byte = [0];
        reader.read_exact(&mut byte)?;
        len |= usize::from(byte[0] & 127) << shift;
        if byte[0] < 128 {
            ensure!(
                (1..=32 << 20).contains(&len),
                "invalid CAR section length {len}"
            );
            let mut data = vec![0; len];
            reader.read_exact(&mut data)?;
            return Ok(data);
        }
    }
    bail!("invalid CAR varint")
}

fn resolve<T: serde::de::DeserializeOwned>(nodes: &Nodes, link: &Link) -> Result<T> {
    Ok(serde_cbor::from_slice(
        nodes.get(link.as_slice()).context("missing CAR link")?,
    )?)
}

fn payload(nodes: &Nodes, frame: Frame) -> Result<Vec<u8>> {
    let Frame(kind, hash, index, total, data, next) = frame;
    ensure!(
        kind == 6 && index.unwrap_or(0) == 0,
        "invalid first data frame"
    );
    let mut bytes = data.into_vec();
    let mut pending = next.unwrap_or_default();
    let total = total.unwrap_or(1);
    ensure!(
        total > 0 && total <= nodes.len() + 1,
        "invalid data frame count"
    );
    if total == 1 && pending.is_empty() {
        return Ok(bytes);
    }

    // Continuation links may branch. The frame index defines byte order.
    let mut parts = vec![None; total - 1];
    while let Some(link) = pending.pop() {
        let Frame(kind, h, index, t, data, next) = resolve(nodes, &link)?;
        let i = index.context("missing data frame index")?;
        ensure!(
            kind == 6 && h == hash && t == Some(total) && (1..total).contains(&i),
            "invalid continuation frame"
        );
        ensure!(parts[i - 1].replace(data).is_none(), "duplicate data frame");
        pending.extend(next.unwrap_or_default());
    }
    for part in parts {
        bytes.extend_from_slice(&part.context("missing data frame")?);
    }
    Ok(bytes)
}

fn decompress(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut decoder = zstd::Decoder::new(bytes)?;
    decoder.window_log_max(27)?;
    decoder
        .take(128 * 1024 * 1024 + 1)
        .read_to_end(&mut output)?;
    ensure!(output.len() <= 128 * 1024 * 1024, "oversized metadata");
    Ok(output)
}

// Fields added to the ledger protobuf after Solana 1.18.
#[derive(Message)]
struct Cost {
    #[prost(uint64, optional, tag = "17")]
    units: Option<u64>,
}
#[derive(Message)]
struct Partitions {
    #[prost(message, optional, tag = "2")]
    count: Option<u64>,
}

fn transaction(nodes: &Nodes, link: &Link, slot: u64, position: usize) -> Result<Value> {
    let Transaction(kind, wire, meta, s, index) = resolve(nodes, link)?;
    ensure!(
        kind == 0 && s == slot && index.unwrap_or(position) == position,
        "invalid transaction position"
    );
    let transaction: VersionedTransaction = bincode::serde::decode_from_slice(&payload(nodes, wire)?, bincode::config::legacy()).map(|(v, _)| v)?;
    let meta = payload(nodes, meta)?;
    let mut cost = None;
    let tx = if meta.is_empty() {
        TransactionWithStatusMeta::MissingMetadata(
            transaction
                .into_legacy_transaction()
                .context("missing versioned transaction metadata")?,
        )
    } else {
        let bytes = decompress(&meta)?;
        let meta = match generated::TransactionStatusMeta::decode(bytes.as_slice()) {
            Ok(proto) => {
                cost = Cost::decode(bytes.as_slice())?.units;
                proto.try_into()?
            }
            Err(_) => bincode::serde::decode_from_slice::<StoredTransactionStatusMeta, _>(&bytes, bincode::config::legacy()).map(|(v, _)| v)?.into(),
        };
        TransactionWithStatusMeta::Complete(VersionedTransactionWithStatusMeta {
            transaction,
            meta,
        })
    };
    let mut value = serde_json::to_value(tx.encode(UiTransactionEncoding::Json, Some(0), true)?)?;
    // The 1.18 encoder leaves stackHeight null for top-level instructions.
    if let Some(instructions) = value["transaction"]["message"]["instructions"].as_array_mut() {
        for instruction in instructions {
            instruction["stackHeight"] =
                solana_sdk::instruction::TRANSACTION_LEVEL_STACK_HEIGHT.into();
        }
    }
    if let Some(units) = cost {
        value["meta"]["costUnits"] = units.into();
    }
    Ok(value)
}

fn build_block(
    nodes: &Nodes,
    block: Block,
    hash: &str,
    previous: Option<String>,
) -> Result<Vec<u8>> {
    let Block {
        slot,
        entries,
        meta,
        rewards,
        ..
    } = block;
    let mut transactions = Vec::new();
    for link in entries {
        let Entry(kind, _, _, txs) = resolve(nodes, &link)?;
        ensure!(kind == 1, "expected entry");
        for tx in txs {
            transactions.push(transaction(nodes, &tx, slot, transactions.len())?);
        }
    }
    let mut value = json!({
        "blockhash": hash,
        "previousBlockhash": previous,
        "parentSlot": meta.parent,
        "blockTime": (meta.time != 0).then_some(meta.time),
        "blockHeight": meta.height,
        "rewards": []
    });
    value["transactions"] = Value::Array(transactions);
    // Identity CID used by Old Faithful when rewards are absent.
    if rewards.as_slice() != [0, 1, 0x55, 0, 0] {
        let (kind, s, frame): (u8, u64, Frame) = resolve(nodes, &rewards)?;
        ensure!(kind == 5 && s == slot, "invalid rewards");
        let bytes = decompress(&payload(nodes, frame)?)?;
        let rewards: Vec<Reward> = match generated::Rewards::decode(bytes.as_slice()) {
            Ok(proto) => {
                if let Some(n) = Partitions::decode(bytes.as_slice())?.count {
                    value["numRewardPartitions"] = n.into();
                }
                proto.into()
            }
            // Pre-protobuf archives use either full rewards or just (pubkey, lamports).
            Err(_) => match bincode::serde::decode_from_slice(&bytes, bincode::config::legacy()).map(|(v, _)| v) {
                Ok(rewards) => rewards,
                Err(_) => bincode::serde::decode_from_slice::<Vec<(String, i64)>, _>(&bytes, bincode::config::legacy()).map(|(v, _)| v)?
                    .into_iter()
                    .map(|(pubkey, lamports)| Reward {
                        pubkey,
                        lamports,
                        ..generated::Reward::default().into()
                    })
                    .collect(),
            },
        };
        value["rewards"] = serde_json::to_value(rewards)?;
    }
    Ok(serde_json::to_vec(&value)?)
}

fn read_block(reader: &mut impl BufRead) -> Result<Option<(Nodes, Block)>> {
    let mut nodes = Nodes::new();
    let mut buffered = 0;
    while !reader.fill_buf()?.is_empty() {
        let record = section(reader)?;
        // Old Faithful uses CIDv1 DAG-CBOR SHA-256. CBOR links prefix the CID with zero.
        ensure!(
            record.len() > 37 && record.starts_with(&[1, 0x71, 0x12, 32]),
            "invalid Old Faithful CID"
        );
        let (cid, data) = record.split_at(36);
        ensure!(
            solana_sdk::hash::hash(data).as_ref() == &cid[4..],
            "CAR CID mismatch"
        );
        ensure!((0x82..=0x97).contains(&data[0]), "invalid CAR tuple");
        match data[1] {
            3 | 4 => continue, // subset and epoch indexes
            0 | 1 | 5 | 6 => {
                buffered += record.len();
                ensure!(buffered <= 256 << 20, "oversized CAR block");
                nodes.insert([&[0], cid].concat(), data.to_vec());
                continue;
            }
            2 => (),
            kind => bail!("unknown CAR node kind {kind}"),
        }
        return Ok(Some((nodes, serde_cbor::from_slice(data)?)));
    }
    ensure!(nodes.is_empty(), "incomplete block at end of CAR");
    Ok(None)
}

pub fn run(args: Args) -> Result<()> {
    let start = Instant::now();
    let from = args.from_slot.unwrap_or(0);
    let to = args.to_slot.unwrap_or(u64::MAX);
    ensure!(from <= to, "from-slot exceeds to-slot");
    let input: Box<dyn Read> =
        if args.car.starts_with("http://") || args.car.starts_with("https://") {
            let client = reqwest::blocking::Client::builder().timeout(None).build()?;
            Box::new(
                client
                    .get(&args.car)
                    .header("Range", "bytes=0-")
                    .send()?
                    .error_for_status()?,
            )
        } else {
            Box::new(File::open(&args.car)?)
        };
    let mut reader = BufReader::new(input);
    let header: Header = serde_cbor::from_slice(&section(&mut reader)?)?;
    ensure!(
        header.version == 1 && !header.roots.is_empty(),
        "expected a rooted CARv1 archive"
    );

    let runtime = tokio::runtime::Runtime::new()?;
    let mut node =
        StorageNode::new_with_data_dir("import".into(), String::new(), u64::MAX, args.data_dir);
    runtime.block_on(node.initialize())?;
    let mut last: Option<(u64, String)> = None;
    let mut imported = 0u64;
    let mut skipped = 0u64;
    let mut raw = 0u64;
    let mut stored = 0u64;
    let result = (|| -> Result<()> {
        while let Some((nodes, block)) = read_block(&mut reader)? {
            let slot = block.slot;
            let parent = block.meta.parent;
            if let Some((prev, _)) = &last {
                ensure!(slot > *prev, "CAR blocks out of order");
                skipped += slot
                    .min(to.saturating_add(1))
                    .saturating_sub(from.max(prev + 1));
            }
            if slot > to {
                break;
            }
            let Entry(kind, _, hash, _) = resolve(
                &nodes,
                block.entries.last().context("block without entries")?,
            )?;
            ensure!(kind == 1 && hash.len() == 32, "invalid final entry");
            let hash = Hash::new_from_array(hash.as_slice().try_into()?).to_string();
            if slot >= from {
                if node.block_index.contains_key(&slot) {
                    skipped += 1;
                } else {
                    let previous = match &last {
                        _ if slot == 0 => Some(hash.clone()),
                        Some((s, h)) if *s == parent => Some(h.clone()),
                        _ if node.block_index.contains_key(&parent) => {
                            let bytes = runtime.block_on(node.retrieve_block(parent))?;
                            Some(
                                serde_json::from_slice::<Value>(&bytes)?["blockhash"]
                                    .as_str()
                                    .context("missing parent hash")?
                                    .to_owned(),
                            )
                        }
                        None => args.previous_blockhash.map(|h| h.to_string()),
                        _ => None,
                    };
                    if previous.is_none() {
                        eprintln!("Slot {slot}: parent {parent} unavailable, storing null previousBlockhash");
                    }
                    let bytes = build_block(&nodes, block, &hash, previous)
                        .with_context(|| format!("slot {slot}"))?;
                    let metadata = runtime.block_on(node.store_block_deferred(slot, &bytes))?;
                    imported += 1;
                    raw += bytes.len() as u64;
                    stored += std::fs::metadata(metadata.file_path)?.len();
                    if imported.is_multiple_of(4096) {
                        runtime.block_on(node.save_block_index())?;
                    }
                }
            }
            last = Some((slot, hash));
            if slot == to {
                break;
            }
        }
        Ok(())
    })();
    if imported > 0 {
        runtime.block_on(node.save_block_index())?;
    }
    println!("blocks imported={imported} skipped slots={skipped} raw bytes={raw} stored bytes={stored} elapsed={:?}", start.elapsed());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_frame_indices_and_requires_all_parts() {
        let mut nodes = Nodes::new();
        for i in [1, 2] {
            let frame =
                serde_cbor::to_vec(&(6, None::<u64>, i, 3, ByteBuf::from(vec![i]))).unwrap();
            nodes.insert(vec![i], frame);
        }
        let first = || {
            Frame(
                6,
                None,
                Some(0),
                Some(3),
                ByteBuf::from(vec![0]),
                Some(vec![ByteBuf::from(vec![1]), ByteBuf::from(vec![2])]),
            )
        };
        assert_eq!(payload(&nodes, first()).unwrap(), [0, 1, 2]);
        nodes.remove(&vec![2]);
        assert!(payload(&nodes, first()).is_err());
    }
}
