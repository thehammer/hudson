# Catalogs

An A2UI catalog is the set of components and functions a described interface
may name (see [docs/content.md](../docs/content.md)). A catalog is data: a JSON
file in the A2UI catalog format that each renderer implements. Hudson ships
catalogs of generic components here and takes no package dependency on A2UI.

| Catalog | Identity | State |
| --- | --- | --- |
| Instruments, v1 | `https://github.com/thehammer/hudson/catalogs/instruments/v1/catalog.json` | Built: `KeyValueRow` |

An identity is a name, never an address to fetch.

## The identity rule

A component, once shipped under an identity, never changes meaning. A new
meaning gets a new version (`v2`), under a new identity. A renderer may
restyle a component; it may not make it mean something else.

## Adding a component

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

- `KeyValueRow` (Built): one key and its value, side by side, as plain text.
  The key sits in a narrow column aligned to its trailing edge; the value
  fills the rest and wraps. No markdown, links or images, no action, no fetch.
- A status dot (Designed).
- A gauge (Designed).
