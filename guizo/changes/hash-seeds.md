### Fixed

- The libraries of `guizo/stack` give a seed drawn at random to the maps and sets whose keys others may choose. With Guizo the default seed is fixed, so chosen keys could all collide: in `rpc`, one request in CBOR or MessagePack. `guizo/ci/hash_seeds.py` refuses a new one that gives no reason.
