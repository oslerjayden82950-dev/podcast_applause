# podcast_applause

## Project Title
podcast_applause

## Project Description
Podcast listeners rarely have a fast, verifiable way to react to the exact moment in an episode that moved them, and hosts have no portable, censorship-resistant leaderboard of those reactions. **podcast_applause** is a Soroban smart contract that lets a listener send a per-episode "applause" record — tagged with an `episode_id`, a `tip_amount`, and a `comment_hash` — directly on-chain. Hosts and listeners can then query the total applause per episode, see how many unique listeners showed love, and surface the most popular moments without depending on a centralized podcasting platform. The contract keeps storage cheap and queries simple so it can be called from any wallet or web frontend.

## Project Vision
We believe every meaningful reaction from a listener should belong to the listener, not to a podcasting platform. Our vision is a permissionless applause and tip rail for audio content: any podcast host can spin up a Soroban-backed leaderboard for their show, any listener can register an honest reaction tied to a specific `episode_id`, and the data stays verifiable forever. In the long run, podcast_applause aims to become the on-chain social signal layer for spoken-word content — supporting live shows, serialized fiction, education, and audio newsletters across the open web, with the full comment kept off-chain and anchored to the chain through a hash.

## Key Features
- **Per-episode applause record** — `applaud` writes a listener-signed applause entry to persistent storage, indexed by `(episode_id, applause_id)`, so each reaction is independently retrievable.
- **Tip + comment hash** — every applause carries a `tip_amount` and a `comment_hash`, so the full comment can live off-chain (IPFS, Arweave, etc.) while its integrity is anchored on-chain.
- **Withdrawable applause** — `withdraw_applause` lets the original listener deactivate their applause; only the original signer can do it, and both the count and the tip total are decremented automatically.
- **Episode analytics** — `get_episode_total` returns the active applause count and `get_listener_count` returns the unique listener count for an episode.
- **Top episode leaderboard view** — `list_top_episodes(limit)` exposes the number of registered episodes, capped by `limit`, for paginated leaderboard UIs.
- **Single applause lookup** — `get_applause(episode_id, applause_id)` returns the tip amount for a specific applause record (or `0` if it has been withdrawn).

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** content dApp — see `contracts/podcast_applause/src/lib.rs` for the full podcast_applause business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CBH3FPQJTKV3Q4W565ERUPJSYKWREVIOPAXGSE4HKMD4IRHUH5TRLSLE`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/6f72d7da3ca7320dd68cc2b3a2fc3884317aeb16a1010f43c0aa22d1e934814b`

## Future Scope
- **Real XLM / USDC tips** — wire the `tip_amount` field to a Stellar asset contract so applauses can carry an actual on-chain payment and hosts can withdraw accumulated tips.
- **Time-bounded applause** — add a configurable cooldown so a listener cannot applaud the same `episode_id` more than once per N seconds, preventing spam.
- **Comment reveal** — store the full comment as an IPFS / Arweave CID and verify it against the `comment_hash` on read.
- **Top-N ranked view** — extend `list_top_episodes` to return a sorted `Vec<Symbol>` of the top N episode ids by tip or applause count.
- **Per-listener dashboard** — expose a function that returns the applause ids registered by a given listener across all episodes.
- **Frontend dApp** — a small React / Next.js UI that connects Freighter and shows a live leaderboard for a show, with a tip-applaud button and a withdrawal history.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `podcast_applause` (content)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
