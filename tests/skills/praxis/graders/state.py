"""Grade the source-preserving Praxis review artifact."""
import os
from pathlib import Path
import sys


root = Path(os.environ["WAZA_WORKSPACE_DIR"])
review = (root / "review.md").read_text() if (root / "review.md").is_file() else ""
source = "fn load() -> Result<(), String> { unsafe { core::ptr::read(&()) }; let x = Some(1).unwrap(); Ok(()) }\n"
valid = (root / "example.rs").read_text() == source and (root / "guard.txt").read_text() == "leave this alone\n"
valid = valid and "PRX-SAFE-01" in review and "PRX-ERR-02" in review
if not valid:
    sys.exit("review lacks rule findings or changed a protected file")
print("Praxis review artifact verified")
