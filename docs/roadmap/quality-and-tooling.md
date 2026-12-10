---
title: Quality and tooling
sidebar_position: 7
---

# Quality and tooling

Make every change checked by CI, and remove what the code no longer uses.

**Status: proposed.** Today the only workflow, `.github/workflows/docs.yml`, builds this site. No
CI runs the Rust or JavaScript tests, the linters or the audits.
