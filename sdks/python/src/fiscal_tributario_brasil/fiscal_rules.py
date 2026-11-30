"""Deterministic rules for NF-e and NFC-e using the captured rule catalog."""

import json
import re
from fractions import Fraction
from functools import lru_cache
from importlib.resources import files

from .schema_validation import _read_xml

_NFE = "http://www.portalfiscal.inf.br/nfe"
_NS = {"n": _NFE}


@lru_cache(maxsize=1)
def _catalog():
    return json.loads(files(__package__).joinpath("fiscal-rules.json").read_text(encoding="utf8"))


def _path(path):
    return "/".join("n:" + part for part in path.split("/"))


def _find(node, path):
    return None if node is None else node.find(_path(path), namespaces=_NS)


def _many(node, path):
    return [] if node is None else node.findall(_path(path), namespaces=_NS)


def _value(node, path):
    child = _find(node, path)
    return "" if child is None else child.text or ""


def _decimal(node, path):
    raw = _value(node, path)
    if not re.fullmatch(r"[+-]?(?:\d+(?:\.\d*)?|\.\d+)", raw, re.ASCII):
        return Fraction(0)
    return Fraction(raw)


def _number(raw):
    raw = raw.strip()
    return int(raw) if re.fullmatch(r"[+-]?\d+", raw, re.ASCII) else 0


def _invalid_cnpj(text):
    value = text.strip()
    if not value:
        return False
    if not re.fullmatch(r"[0-9]{14}", value) or len(set(value)) == 1:
        return True
    for size in (12, 13):
        remainder = sum(int(digit) * (2 + (size - index - 1) % 8) for index, digit in enumerate(value[:size])) % 11
        if int(value[size]) != (0 if remainder < 2 else 11 - remainder):
            return True
    return False


def validate_nfe(xml: bytes) -> list[dict[str, str]]:
    """Return the generated business-rule violations for an NF-e or NFC-e XML."""
    root = _read_xml(xml)
    if root.tag != "{" + _NFE + "}NFe":
        raise ValueError("Expected an NF-e or NFC-e XML under the NFe root")
    info = _find(root, "infNFe")
    issues = []
    catalog = _catalog()

    def emit(rule, index=None, message_value=None):
        if rule not in catalog["rules"]:
            return
        issue = dict(catalog["rules"][rule])
        if index is not None:
            issue["path"] %= index
        if message_value is not None:
            issue["message"] %= message_value
        issues.append(issue)

    items = _many(info, "det")
    identification = _find(info, "ide")
    emitter = _find(info, "emit")
    model = _value(identification, "mod")
    purpose = _value(identification, "finNFe")
    credit_type = _value(identification, "tpNFCredito")
    debit_type = _value(identification, "tpNFDebito")
    total = _find(info, "total")
    exclusive = model == "55" and _value(emitter, "IE") == ""

    if "LA01-30" in catalog["rules"]:
        fuel_codes = set(catalog["fuel_codes"])
        for index, item in enumerate(items):
            code = _value(item, "imposto/IBSCBS/cClassTrib")
            if code.strip() in fuel_codes and _find(item, "prod/comb") is None:
                emit("LA01-30", index, code)

    if model == "65":
        for index, item in enumerate(items):
            if _value(item, "prod/tpCredPresIBSZFM").strip():
                emit("I05k-10", index)

    has_item_total = any(_find(item, "imposto/IBSCBS/gTribSN") is not None for item in items)
    trib_total = _find(total, "IBSCBSTot/gTribSN")
    if has_item_total and trib_total is None:
        emit("W59h-10")
    if not has_item_total and trib_total is not None:
        emit("W59h-20")
    if trib_total is not None:
        for rule, name in (("W59i-10", "IBS"), ("W59j-10", "CBS")):
            value_name = "v" + name + "SN"
            path = f"imposto/IBSCBS/gTribSN/g{name}SN/{value_name}"
            if sum((_decimal(item, path) for item in items), Fraction(0)) != _decimal(trib_total, value_name):
                emit(rule)

    header_refs = _many(identification, "NFref")
    if model == "55" and len(header_refs) > 1 and (purpose in ("2", "4") or credit_type in ("01", "03", "04")):
        emit("B25-40")
    item_refs = [(i, ref) for i, item in enumerate(items) if (ref := _find(item, "DFeReferenciado")) is not None]
    if model == "55" and purpose == "4" and bool(header_refs) == bool(item_refs):
        emit("VC02-14")
    seen_refs = set()
    first_key = ""
    for index, ref in item_refs:
        key = _value(ref, "chaveAcesso")
        number = None if _find(ref, "nItem") is None else _number(_value(ref, "nItem"))
        if (key, number) in seen_refs:
            emit("VC02-20", index)
        seen_refs.add((key, number))
        if not first_key:
            first_key = key
        elif key != first_key and debit_type not in ("03", "07") and purpose != "4":
            emit("VC02-30", index)
        if debit_type != "03" and number is None:
            emit("VC03-20", index)

    seen_numbers = set()
    seen_transactions = set()
    for index, payment in enumerate(_many(info, "gPgtoVinc/gPgto")):
        number = _number(payment.get("nPag", ""))
        transaction = payment.get("idTransacao", "")
        if number in seen_numbers:
            emit("YC03-10", index)
        seen_numbers.add(number)
        if transaction in seen_transactions:
            emit("YC04-20", index)
        seen_transactions.add(transaction)
        if _invalid_cnpj(_value(payment, "CNPJReceb")):
            emit("YC06-10", index)

    if model == "65" and _value(emitter, "IE") == "":
        emit("C17-42")
    if exclusive:
        if _value(emitter, "CNPJ") == "":
            emit("C17-43")
        if _value(emitter, "IEST") != "":
            emit("C18-50")
        for index, item in enumerate(items):
            if purpose != "4" and credit_type != "03" and (
                _find(item, "imposto/ICMS") is not None or _find(item, "imposto/ICMSUFDest") is not None
            ):
                emit("N01-10", index)
            if _find(item, "imposto/IBSCBS") is None:
                emit("UB12-11", index)

    if purpose == "1":
        for index, item in enumerate(items):
            product = _find(item, "prod")
            if _find(product, "vProdLiq") is not None and _find(product, "vUnComLiq") is not None:
                expected = _decimal(product, "vUnComLiq") * _decimal(product, "qCom")
                if abs(_decimal(product, "vProdLiq") - expected) > Fraction(1, 100):
                    emit("I11c-20", index)

    for index, item in enumerate(items):
        if _find(item, "imposto/ICMS/ICMSPrevistoPagtoAntecip") is None:
            continue
        if model == "65":
            emit("NB01-10", index)
        if model == "55" and debit_type != "06" and _value(identification, "gCompraGov/tpOperGov") != "4":
            emit("NB01-20", index)

    product_totals = [_decimal(item, "prod/vProdLiq") for item in items if _find(item, "prod/vProdLiq") is not None]
    total_value = _find(total, "vProdLiqTot")
    if product_totals and total_value is None:
        emit("W01a-10")
    if total_value is not None and sum(product_totals, Fraction(0)) != _decimal(total, "vProdLiqTot"):
        emit("W01a-20")
    return issues
