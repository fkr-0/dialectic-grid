# Browser Multiplayer

Dialectic Grid keeps the existing `GridWorkspace` document and SHA-256 audit chain as the semantic base. Multiplayer is an additive browser layer in `web/multiplayer.mjs`: transports carry bounded session operations, while every participant rebuilds the same verified grid by sorting and replaying those operations.

## Session model

A room has one participant host, a fixed base grid document, a debate mode, and admitted members. The host creates the room from the currently verified browser grid. Joiners identify as either participants or read-only spectators. While connected, grid replacement, resizing, and import are disabled so every peer keeps the same topology; leaving a room retains the last synchronized grid as normal local work.

Cell edits are field-level patches over thesis, antithesis, and synthesis. Each operation carries a Lamport clock, actor-local sequence, source field stamps, timestamp, and optional turn metadata. Ordering is deterministic: Lamport clock, actor ID, sequence, then operation ID. Independent edits to different fields merge. Concurrent stale edits to the same field are both replayed into provenance; the later deterministic operation wins the materialized field and the overwritten value remains visible through the conflict log. Duplicate operation IDs are idempotent.

Turn-based rooms cycle both the active participant and required field:

```text
Alice / thesis -> Bob / antithesis -> Alice / synthesis -> Bob / thesis -> ...
```

A turn operation that comes from the wrong participant, edits the wrong field, or has stale turn metadata is rejected. Spectators can receive state and presence but cannot create mutation operations.

Presence is deliberately advisory rather than provenance authority. It reports display name, participant/spectator role, and the cell a peer is currently editing.

## PeerJS P2P

Select **PeerJS P2P**, create a room, and share its room ID. The host advertises the deterministic PeerJS ID `dialectic-grid-<room-id>`; joiners connect to that host and the host forwards room messages to the other data connections. PeerJS is lazy-loaded only when this transport is selected, from the version-pinned URL declared by `PEERJS_CDN`.

PeerJS uses WebRTC data connections. The public PeerJS signaling service is therefore an availability dependency for the default setup even though grid payloads move peer-to-peer after connection establishment. A deployment that requires controlled signaling should provide its own compatible PeerJS infrastructure or use the relay transport. PeerJS payloads are rejected before send/forward when their serialized UTF-8 JSON exceeds 256 KiB.

## WebSocket relay

Select **WebSocket relay** and provide a `wss://` endpoint. The static client intentionally does not require a particular server framework. A relay implements two JSON frame shapes:

```json
{"schema":"dialectic-grid/relay-v1","kind":"join","roomId":"room-1234","actorId":"alice"}
{"schema":"dialectic-grid/relay-v1","kind":"message","roomId":"room-1234","actorId":"alice","payload":{"type":"..."}}
```

The relay should register each socket after the join frame and broadcast later message frames only to sockets in the same room. It should preserve the frame verbatim rather than inventing application operations. The browser ignores self echoes. Messages whose serialized UTF-8 JSON exceeds 256 KiB are rejected client-side.

For an HTTPS deployment, use `wss://`; browsers block insecure `ws://` mixed content.

## Trust boundary

The browser multiplayer protocol is collaboration transport, not user authentication. Actor IDs are bounded session identifiers, not signatures, and neither the relay nor PeerJS signaling is treated as semantic authority. Use authenticated relay access and deployment-specific identity controls when rooms cross a trusted group. The immutable grid provenance detects state/history divergence, but it does not turn an unauthenticated actor ID into cryptographic identity.

The default browser artifact still has no build step. The PeerJS script is an optional runtime dependency; the WebSocket transport uses the browser-native API.
