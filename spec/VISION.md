# vault: vision

Vault is for a participant whose mods need secrets, such as an API key or a token: it keeps them
in a mod of the participant's own and lets each one reach only the mods the participant granted
it, unlike a host that keeps secrets for every mod.

## Why

Some mods need the participant's secrets: an API key, a token. The host keeps no secret for mods:
it keeps its own surface minimal and has mods do most of the work. So a mod keeps them: the vault.

Very few mods should read a secret at all: most should use a key without ever seeing it. Reading a key is still allowed where it is the
best route, with the participant's approval.

## Goals

- **V1 Keys in one place.** The participant gives each key once, and every mod they grant it to
  can use it.
- **V2 Few mods read a key.** Most mods use a key without ever reading it. A mod that must read a
  key itself reads only the keys the participant approved for it.
- **V3 The participant sees it all.** The participant sees every key with where it comes from,
  which mods may read which key, and who read what.
- **V4 Makers build without real secrets.** A maker builds and previews a mod that uses keys
  without any participant's real value.

## Non-goals

- **VB1** Never a host change of its own: what the vault needs from the host is the host's to
  design.
- **VB2** Never a value to a caller whose approved scope does not name its key.
- **VB3** Never a value shown back on the page, in a log or in an error.
- **VB4** Never a network grant: the vault sends nothing anywhere.

## Priorities

1. The participant keeps keys in the vault, approves which mods read which keys, and sees every
   read; makers build without real values (V1, V2, V3, V4).
2. Most mods use a key they never read, once the participant has a way for mods to use a key without
   receiving it (V2).

## Success

- A participant gives a key once; a mod granted that key reads it, a mod without the grant is
  refused, and the participant sees both reads and neither value.
- A maker previews a mod that reads a key, and no participant's value reaches the preview.

## Later

- Keys kept safe even from another program of the participant's on the same device, once the
  host can offer it.
