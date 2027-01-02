### Fixed

- In `guizo/community/tsdb`, two series whose tags have braces are no longer mixed into one, and a point written out of order is still found after its chunk is sealed.
