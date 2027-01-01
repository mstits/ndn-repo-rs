# A small Rust repository for named evidence

This operator tool captures a finite list of original NDN Data packets, verifies them, and later serves the bytes through a new forwarder. The repository never receives a private key. It uses the [same catalog and packet rules](https://github.com/mstits/ndn-svs-rs) as the [Rust MCP server](https://github.com/mstits/ndn-mcp-rs).

## Verify and replay the recorded run

Keep the four repositories in the same parent directory. The offline check requires the Rust core and the sample in the agent lab.

```sh
cargo build --locked
cargo test --locked
sample=../ndn-agent-lab/evidence/container-snapshot
target/debug/ndn-repo check "$sample/catalog.json" "$sample"
```

This sample comes from a macOS reviewer and an analyst in a Linux container. It preserves the two signed conclusions and their expected digests. Raw observations and Sync traffic stay outside this snapshot.

After following the [agent lab setup](https://github.com/mstits/ndn-agent-lab), replay the signed packets on an isolated, empty NDNd.

```sh
cd ../ndn-agent-lab
.venv/bin/python live.py --restore evidence/container-snapshot
```

## Operator commands

| Command | Behavior |
| --- | --- |
| `ndn-repo capture POLICY.json NEW_DIRECTORY` | Fetch every approved object through a local Unix socket and check the publisher and packet digest. Create a new directory of digest-named files only after the full batch verifies. |
| `ndn-repo check POLICY.json DIRECTORY` | Recheck every file against the policy offline. |
| `ndn-repo serve POLICY.json DIRECTORY` | Recheck the entire batch before connecting. Respond to matching Interests on an operator-routed Unix face. |

Use the [MCP policy format](https://github.com/mstits/ndn-mcp-rs) with a required `packet_sha256` for every object. The lab installs static routes with the NDNd control tool inside the private network. A standalone operator must provide routes to the repository face. The server supports the exact unsigned Interest profile in the Rust core and returns the original Data, echoing the incoming LP PIT token.

Trust the expected catalog through a separate channel. Replacing both packets and the catalog would replace the trust anchors. The bundled catalog is for reproducible testing. Data is stored in plaintext. A partial write can leave a directory, but an incomplete set cannot start serving. Capture into a new directory to retry. There is no automatic retention policy, replication, read authorization at the NDN layer or support for segmented objects. Limit access to the forwarder.

## Historical and current authority

This repository preserves exact signed packets under the supplied snapshot catalog. It has no live membership feed. A historical signature check alone cannot establish that a publisher is still authorized. For current decisions use the [live MCP reader](https://github.com/mstits/ndn-mcp-rs#subscribe-to-a-live-peer) with a trusted peer index and current revocation policy. Keep a separate retention and access policy for previously distributed copies.
