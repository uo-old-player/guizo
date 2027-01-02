### Added

- A library that checks a design, `model`: it goes through every state that can be reached, and gives the shortest way to one that breaks a promise, a dead end, or a round that never comes to its end. A search that met a limit never says that the promises hold. It also compares real code with its model, and says whether the answers that threads got could have come one after the other ([page](https://github.com/guizo-project/guizo/blob/main/guizo/stack/model/README.md)).
