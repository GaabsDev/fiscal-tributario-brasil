"""Models generated from audited Fiscal IR."""
from dataclasses import dataclass
from typing import Any

@dataclass(frozen=True, slots=True)
class FiscalDocument:
    infnfe: str
    signature: dict[str, Any]
    infnfesupl: str | None = None

    def validate(self) -> tuple[str, ...]:
        errors: list[str] = []
        if self.infnfe is None or self.infnfe == "":
            errors.append("infNFe is required")
        if self.signature is None:
            errors.append("Signature is required")
        return tuple(errors)
