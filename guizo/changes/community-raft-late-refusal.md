### Fixed

- In `guizo/community/raft`, a late refusal no longer stops a follower from receiving new entries: the leader never goes back behind what the follower confirmed, and a follower that already holds a snapshot says so.
