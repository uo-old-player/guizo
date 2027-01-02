### Added

- A patch for `once_cell` 1.21.4. Both cell types use Guizo's `Clone::clone_from`, which clones the source and replaces the destination. This drops in-place reuse of the old value.
