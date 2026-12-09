# Vault: functional specification

What the vault does, seen from the participant, from a mod that reads a key, and from a maker who
builds such a mod. Below `VISION.md`, above `TECHNICAL.md`. Requirement ids are `F-<AREA>-<n>`;
tests cite them. watane's own requirements are cited as `watane F-VAULT-4` and are watane's to keep.
Statements of what the vault does are decided requirements; "may" and "can" about a person or a mod
describe what the vault allows or enables.

## Terms

| Term | Meaning |
|---|---|
| key | the name of one secret: one or more segments of `a` to `z` and `0` to `9`, joined by single dots, at most 128 characters (`jev.key`, `gh.token`) |
| value | the secret a key holds: text of 1 to 16384 bytes |
| typed value | a value the participant typed on the vault page; it lives in the vault's own state |
| environment value | a value from a host environment variable under the vault's prefix `WATANE_VAULT_`, read at each use |
| reference | a typed value of the exact form `${WATANE_VAULT_<NAME>}`: it reads that variable at each use |
| source | where a key's value comes from: typed, environment, or missing |
| caller | a mod that calls the read interface, named by its identity (`local/<slug>` or `<publisher>/<slug>`) |
| scope | the text a caller stated for the read interface and the participant approved with the call grant (`watane F-VAULT-4`); the vault reads it as a list of patterns |
| pattern | one entry of a scope: a key, `<key>.*`, or `*` |
| covers | a pattern covers a key when it equals the key, when it is `<p>.*` and the key starts with `<p>.`, or when it is `*`; a scope covers a key when one of its patterns does |
| read log | the vault's record of each read: when, which caller, which key, and the outcome; never a value |
| scripted fake | a second mod of the same interface, "Vault (scripted)", that answers from fixture values a maker sets, for previews and contract tests of consumers |
| bad-key, not-found, not-in-scope | the three errors of the read interface |

## Requirements

### 2.1 Keys and values (serves the vision's Decisions: "Keys and sources"; "Stored plain first")

- **F-KEY-1** If a key breaks the form of the terms table, the vault refuses it with bad-key, on the page and in a read.
- **F-KEY-2** When the participant types a value for a key on the page, the vault keeps it as a typed value; typing a value for that key again replaces it.
- **F-KEY-3** When the participant deletes a typed value, the vault forgets it; an environment value of that key applies again.
- **F-KEY-4** Each host environment variable `WATANE_VAULT_<REST>` that the vault is granted gives the key made of `<REST>` in lower case with each `_` read as `.` (`WATANE_VAULT_GH_TOKEN` gives `gh.token`). The vault reads it at each use, so a changed environment applies at the next read. A variable whose `<REST>` gives no valid key is ignored.
- **F-KEY-5** When a key has both a typed value and an environment value, the typed value wins.
- **F-KEY-6** When a reference is read, the vault gives the value of the variable it names at that time, or not-found when the variable is absent. If a typed value starts with `${` and is not a reference to a `WATANE_VAULT_` variable that gives a valid key, the vault refuses it.
- **F-KEY-7** If a typed value is empty or longer than 16384 bytes, the vault refuses it.
- **F-KEY-8** Typed values are kept in plain text in the vault's own state; the vault does not encrypt them (the vision, "Stored plain first").

### 2.2 The read interface (serves the vision's Owns: "the public interface"; Never: "a value to a caller whose approved scope does not name its key")

- **F-READ-1** When a caller asks for a key that its scope covers and that has a value, the vault returns the value.
- **F-READ-2** If the caller's scope does not cover the key, the vault answers not-in-scope, whether the key exists or not.
- **F-READ-3** If the caller's scope covers the key and the key has no value, the vault answers not-found.
- **F-READ-4** If the key breaks the form of a key, the vault answers bad-key, before it looks at the scope.
- **F-READ-5** When a caller asks for its keys, the vault lists, sorted, each key that has a value and that the caller's scope covers.
- **F-READ-6** A caller with no approved scope, and any call from a page or an agent, gets not-in-scope for every valid key and an empty list of keys.

### 2.3 Scopes (serves the vision's Decisions: "Who reads which key")

- **F-SCOPE-1** The vault reads a scope as patterns separated by spaces, tabs, line ends or commas. A pattern that is not a key, `<key>.*` or `*` covers nothing.
- **F-SCOPE-2** The vault decides each read from the scope that watane gives it for that call; it never takes authority from a scope it saw before, so a changed or withdrawn approval applies at the next call.

### 2.4 No value shown (serves the vision's Never: "a value shown back on the page, in a log or in an error"; "a network grant")

- **F-SECRET-1** The page never shows a value once it is typed, and no function of the vault returns a value except a read by a caller whose scope covers the key. For a reference, the page shows the variable's name, which is not a secret, never its value.
- **F-SECRET-2** No error, read log entry or page of the vault holds a value.
- **F-SECRET-3** If anything but the vault's own page calls a managing function (set, delete, list, log), the vault refuses it with not-page and changes nothing.
- **F-SECRET-4** The vault asks for no network grant.

### 2.5 The page (serves the vision's Decisions: "The page")

- **F-PAGE-1** The page lists every key with its source: typed, environment, or missing; for a reference it shows the variable's name, never its value. A key is missing when it is a reference to an absent variable, or when a known caller's scope names it as a whole key and it has no value.
- **F-PAGE-2** When a typed value hides an environment value, the page says so beside the key.
- **F-PAGE-3** The page lists, for each key, the known callers whose scope covers it. A known caller is one that called the read interface; the vault keeps the scope it saw at that caller's latest call, for this list only (F-SCOPE-2). A granted caller that has not called yet is not listed.
- **F-PAGE-4** The page offers add, replace and delete for typed values. A key with only an environment value offers add, which hides it.
- **F-PAGE-5** The page shows the read log, newest first.

### 2.6 Read log (serves the vision's Decisions: "The page"; Who: "sees who read what")

- **F-LOG-1** Each read by a mod adds one entry to the read log: the time, the caller, the key and the outcome (read, not-found, not-in-scope). For bad-key the entry holds no key text, since a caller could pass a value there.
- **F-LOG-2** The read log keeps 30 days: older entries are dropped at the next read.
- **F-LOG-3** The read log holds at most 2000 entries; the oldest go first.
- **F-LOG-4** A listing of keys is not logged; it gives no value.

### 2.7 For makers (serves the vision's Owns: "its contract tests, and a scripted fake")

- **F-FAKE-1** The vault project provides a scripted fake of the read interface. A maker, through an agent, sets fixture values for keys; the fake answers reads from them with the vault's scope rule and errors, and never from a participant's value or the host's environment.
- **F-FAKE-2** The vault's contract tests of the read interface pass against the vault and against the scripted fake.
- **F-FAKE-3** A preview of the vault reads only the fixture variables the maker gives it (`watane F-VAULT-5`), never the host's environment.

## Quality

- Refusals name their cause: bad-key, not-found, not-in-scope on reads; bad-key, bad-value, not-typed and not-page on the page's functions.
- Visible limits: a key of at most 128 characters; a value of at most 16384 bytes; a read log of 30 days and at most 2000 entries.
- An app started from the Finder does not see variables set in a shell profile (watane); the page shows only what the vault can read.

## Journeys

### J1: Alice keeps her keys in one vault

Alice exports `WATANE_VAULT_GH_TOKEN` and starts watane with the vault installed. On the vault page
she types a value for `jev.key`. The page lists `gh.token` from the environment and `jev.key` as
typed, and shows neither value (F-KEY-2, F-KEY-4, F-PAGE-1, F-SECRET-1). She installs a mod whose
scope is `jev.key`; the install shows that scope with the call grant. That mod reads `jev.key` and
gets her typed value, and its list of keys is `jev.key` alone (F-READ-1, F-READ-5, F-SCOPE-1). A
mod installed with no scope asks for `jev.key` and is refused with not-in-scope (F-READ-2,
F-READ-6). The page now lists the first mod beside `jev.key`, and the read log shows both reads,
the refusal too, with no value (F-PAGE-3, F-LOG-1, F-SECRET-2). She replaces and then deletes the
typed value (F-KEY-2, F-KEY-3).

### J2: A maker builds on the vault

Dave's mod reads a key. His contract tests fake the read interface; his preview uses the scripted
fake, where his agent sets a fixture value, and his mod's scope decides what it gets (F-FAKE-1,
F-FAKE-2). No value of Alice's reaches the preview (F-FAKE-3).

## Later

- OS secure storage of typed values through a host capability, once watane designs it (the vision,
  Order of work 3).
- Listing every granted caller with its scope before its first call: it needs watane to tell a
  provider the scopes approved for it.

## Open

- O-1 The vision's interface package is `secrets:vault@0.1.0`; watane accepts only the namespace
  `mods` for a mod's package, so the interface is built as `mods:vault@0.1.0` `read` with the same
  functions and errors. Options: keep `mods:vault` (a provider of another publisher
  serves it under the same package name); or ask watane for a second namespace. Owner: the deputy,
  with the human.
