# Catalogs

An A2UI catalog is the set of components and functions a described interface
may name (see [docs/content.md](../docs/content.md)). A catalog is data: a JSON
file in the A2UI catalog format that each renderer implements. Hudson ships
catalogs of generic components here and takes no package dependency on A2UI.

| Catalog | Identity | State |
| --- | --- | --- |
| Instruments, v1 | `https://github.com/thehammer/hudson/catalogs/instruments/v1/catalog.json` | Defined: `KeyValueRow` |

Defined means Hudson ships the definition only; no renderer implements it
here. An identity is a name, never an address to fetch.

The `$ref`s inside a catalog are absolute
(`https://a2ui.org/specification/v1_0/common_types.json#/$defs/DynamicString`)
because the file lives outside the A2UI specification's directory, so a
relative reference would not resolve there, as the basic catalog's do. Like an
identity, such an address is a name and not a location a renderer or host
fetches: a renderer resolves it against the copy of the A2UI common types it
ships with, consistent with rule 1 of [docs/content.md](../docs/content.md)
(nothing is fetched because of a described interface).

## The identity rule

A component, once shipped under an identity, never changes meaning. A new
meaning gets a new version (`v2`), under a new identity. A renderer may
restyle a component; it may not make it mean something else.

When A2UI moves to a new protocol version, a catalog is not edited to follow
it. The new version is a new catalog (`v2`) with a new identity and its own
`protocolVersion`; the old one stays as it is, still naming the protocol
version it was written against.

## Adding a component

A component added to a catalog is for the host's own interfaces only, unless
its entry says agents may use it.

A component joins a catalog only if it:

1. is needed by a named use;
2. cannot be expressed acceptably with the basic catalog;
3. names nothing of any host;
4. ships on every renderer, or says what older renderers show;
5. has been judged on a screen, in dark and light;
6. has had its redraws counted;
7. never fetches anything;
8. never opens anything without a tap;
9. is never an approval, decision or consent control;
10. says whether agents may use it, and why.

## Components

- `KeyValueRow` (Defined): one key and its value, side by side, as plain text.
  The key sits in a narrow column aligned to its trailing edge; the value
  fills the rest and wraps. No markdown, links or images, no action, no fetch.
  Agents may use it: it shows a key and a value as plain text, takes no action
  and loads nothing.
- A status dot (Designed).
- A gauge (Designed).
