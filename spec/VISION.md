# vault: vision

Vault is for a participant whose mods need secrets, such as an API key or a token: it keeps them
in a mod of the participant's own and gives each one only to the mods the participant granted it,
unlike a host that keeps secrets for every mod.

## Why

Some mods need the participant's secrets: an API key, a token. The host keeps no secret for mods:
it keeps its own surface minimal and has mods do most of the work. So a mod keeps them: the vault.
It holds the participant's secrets in its own state and from the host's environment, and gives one
to a mod the participant granted, for the keys that mod asked for at install.

Most mods never call the vault. They send through a gateway, which reads the key and adds it to
the request, so very few mods need access to the vault. Reading a key is still allowed where it is
the best route.

## Goals

- **V1 Keys in one place.** The participant types a key once on the vault's page, or exports it in
  the environment, and every mod they grant it to can use it.
- **V2 Few mods read a key.** Most mods never read a key: they send through a gateway that adds
  it. A mod that must read a key itself reads only the keys the participant approved for it at
  install.
- **V3 The participant sees it all.** Every key with its source, which mods may read which key,
  and who read what.
- **V4 Makers build without real secrets.** A maker builds and previews a mod that reads keys
  against a scripted stand-in of the vault, never against a participant's value.

## Non-goals

- **VB1** Never a host change of its own: the host surface the vault needs is the host's to
  design.
- **VB2** Never a value to a caller whose approved scope does not name its key.
- **VB3** Never a value shown back on the page, in a log or in an error.
- **VB4** Never a network grant: the vault sends nothing anywhere.

## Trade-offs

- V1 beats V2 when a mod must read a key itself because that is its best route: reading is
  allowed, under a grant the participant sees.

## Priorities

1. The participant keeps keys in the vault, approves which mods read which keys, and sees every
   read; makers build against a scripted stand-in (V1, V2, V3, V4).
2. A gateway is the vault's first real caller, so most mods send with a key they never read (V2).

## Success

- A participant types or exports a key once; a mod granted that key reads it, a mod without the
  grant is refused, and the vault's page shows both reads and neither value.
- A maker previews a mod that reads a key, and no participant's value reaches the preview.

## Later

- Typed values in the operating system's secure storage, through a capability of the host, once
  the host designs one. Typed values are stored plain meanwhile.
