# Recover from an error

If a batch fails, none of its edits are saved. Start with the error code. For a failed edit, look at its key and its zero-based position in the batch.

## The graph changed

`revision_conflict` means the saved revision has advanced. Compare your starting revision to the current one with `impact`, review the intervening changes and preview again.

If a response went missing, first retry the original request unchanged with its original `request_id`. Reusing an ID with different edits or a different expected revision returns `request_id_conflict`.

## A reference is missing

`unknown_key` means the claim or reason key couldn’t be found. Look up the claim with `list_claims` and get its reason keys with `explain`. Search IDs belong to `fetch`.

`before_creation` includes the earliest revision for a claim. Use that number or start replay with `from_creation: true`. For `unknown_revision`, check the current graph and the server you’re connected to.

## The argument is invalid

A `cycle` would let a conclusion justify one of its own requirements. Trace the named claims back to an independent observation. A `definition_conflict` means a key or definition is already in use. Reuse the original when it means the same thing. Otherwise register a distinct claim or reason and decide whether the old one should still count.
