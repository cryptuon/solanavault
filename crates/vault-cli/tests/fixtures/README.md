These are unmodified prefixes of Old Faithful mainnet CARv1 files. They
end on block boundaries and omit the trailing subset and epoch indexes.

```sh
curl -fsS -r 0-37497 https://files.old-faithful.net/0/epoch-0.car -o epoch-0.car
curl -fsS -r 0-83021 https://files.old-faithful.net/950/epoch-950.car -o epoch-950.car
```

The files `rpc1`, `rpc2` and `rpc3` are mainnet RPC responses for slots
1–3. The metadata and rewards assertions use the same query for slot
410400000. To refresh a sample, set `slot` and run

```sh
curl -fsS https://api.mainnet-beta.solana.com -H 'Content-Type: application/json' \
  --data '{"jsonrpc":"2.0","id":1,"method":"getBlock","params":['"$slot"',{"encoding":"json","maxSupportedTransactionVersion":0}]}' -o "rpc$slot"
```
