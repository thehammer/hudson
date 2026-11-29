# Fixtures

The contract for every implementation of Hudson's layout model.

`hudson-core` is the reference. A binding in another language (one that
only decodes trees for a renderer, or one that runs the whole model for a
host) is correct when it agrees with these files. They are plain JSON so any
language can read them.

`crates/hudson-core/tests/fixtures.rs` runs every input here through the
core and fails if a result differs from what the file says. When behaviour
changes on purpose, regenerate the expected results and review the diff:

```sh
HUDSON_BLESS=1 cargo test --test fixtures
```

Never edit an expected result by hand. Add or change an input, then bless.

## How to compare

- **Structure, not bytes.** Compare decoded values. Key order and
  whitespace are not part of the contract.
- **Ratios are 32-bit floats.** Decode them as such and compare them as
  such. The files hold the shortest text that reads back to the same 32-bit
  value (`0.6`, `0.33333334`); an encoder that widens to 64 bits first will
  write different digits for the same ratio and must not be judged on them.
- **`region` is absent when a tabs node has none.** Treat a missing key and
  `null` the same when decoding; leave the key out when encoding.

## The files

### `trees.json`

Trees in their stored form. A renderer needs nothing else.

```json
{ "name": "…", "tree": { … }, "pane_ids": ["…"] }
```

Decode `tree`; encoding it again must give the same structure; its pane ids,
left to right and depth first, are `pane_ids`.

### `layouts.json`

Layouts as written by hand, and the trees they describe.

```json
{ "name": "…", "layout": { … }, "tree": { … } }
```

The three shapes of `layout` are told apart by their fields: `{pane}`,
`{direction, ratios, children}`, `{tabs, active, region?}`.

### `changes.json`

Sequences of changes to one surface, each step with the result the rules
give it.

```json
{ "name": "…",
  "rules": { "anchor": "main", "reserved_prefix": "…", "protected": ["…"],
             "min_protected_share": 0.1, "pinned": "…" },
  "start": { … },
  "steps": [ { "op": "…", …, "expect": { … } } ] }
```

Only `anchor` is required in `rules`. Each step applies to the tree the
steps before it left.

| `op` | Fields | Meaning |
| --- | --- | --- |
| `create_pane` | `pane_id`, `position`, `relative_to`, `author` | Split `relative_to` and put a new pane on the side named. An `agent` may not use a reserved id; a `host` may |
| `apply` | `payload`, `author` | Re-declare the layout: a whole tree (bare or under `tree`), or a flat ratio map |
| `remove_leaf` | `pane_id` | Remove a leaf wherever it is |
| `remove_tab` | `pane_id` | Close a tab |

| `expect` | Meaning |
| --- | --- |
| `{ "tree", "removed", "added" }` | The change was made: the new tree, and the pane ids it removed and added |
| `{ "error": "<code>" }` | A rule refused it. The tree is unchanged |
| `{ "unchanged": true }` | A removal found nothing it could remove. The tree is unchanged |

The codes are `unknown_pane`, `duplicate_pane`, `invalid_position`,
`invalid_layout`, `reserved_pane_id`, `protected_removed`,
`protected_hidden`, `protected_too_small` and `pinned_required`.

### `placements.json`

Single placement decisions.

```json
{ "rules": { "regions": { … }, "views": { … } },
  "cases": [ { "name": "…", "state": { … }, "view": { … },
               "apply_to": { … }, "expect": { … } } ] }
```

A case uses the file's `rules` unless it carries its own.

- `view` is `{ kind, key, label, scope }`. Two views are the same view when
  their `kind` and `key` match. `key` is also the sort key and `label` the
  caption. `scope` is `"standing"`, `"current"` or `{ "subject": "…" }`.
- `state` is `{ regions, taken_pane_ids }`; a region is `{ tabs, active }`
  and a tab is `{ pane_id, view, pinned, lru_rank }`, with `view` null for a
  tab that holds none of the host's views.
- `expect` is `{ "placement": { … } }`, with `"tree"` as well when the case
  has `apply_to` (the placement applied to that tree), or
  `{ "error": "<code>" }`.

The codes are `unknown_view_kind`, `unknown_region`, `region_not_tabbed`,
`region_not_creatable`, `pane_id_taken` and `invalid_rules`.
