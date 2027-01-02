### Fixed

- `two_numbers` of the library `tickets` takes both tickets or none. With one number left it took that ticket and gave `None`, so the number was lost. Its contract now says when it gives two numbers, which ones they are, and where the counter stands after it. Before, a body that always gives `None` was accepted too.
