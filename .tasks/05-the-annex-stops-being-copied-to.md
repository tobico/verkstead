# 05. The Annex stops being copied to

## What to build

A Keeper copies its work settings into its Annex's `config.yaml` at every boot,
which is how an Annex came to work the way the device keeping it does. Four of
the five it copies are records now, and each of tasks 01–04 took its own key
out of the copy-in as it landed; what is left to prove is the whole of it
across a cluster.

The copy-in keeps the at-once numbers and nothing else — they are a fact about
the box the Annex runs on, and the box is the Keeper's. The five reach the
Annex the way the Instructions text already does: as a linked member of the
cluster, pulling the records like any other device. An Annex still takes
nothing up, so a boot neither writes a record of its own nor revives a key
already dropped.

Everything of the Annex's own stays untouched: its binds, where its sessions
live, its languages, and the mark saying whose Annex it is.

## Acceptance criteria

- [ ] A boot copies the at-once numbers into the Annex's file and nothing
      else, and a key already dropped from either file stays dropped.
- [ ] An Annex obeys a work setting saved on its Keeper, and one saved on any
      other device of the cluster, without a boot in between.
- [ ] An Annex writes no record of its own at a boot, and its own machine keys
      stand as they were.
