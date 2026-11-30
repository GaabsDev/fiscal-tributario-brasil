use num_bigint::{BigInt, Sign};
use roxmltree::{Document, Node};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::io;
use std::sync::OnceLock;

const NFE: &str = "http://www.portalfiscal.inf.br/nfe";
pub type FiscalIssue = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Catalog {
    rules: BTreeMap<String, FiscalIssue>,
    fuel_codes: HashSet<String>,
}

static CATALOG: OnceLock<Result<Catalog, serde_json::Error>> = OnceLock::new();

#[derive(Default)]
struct Exact {
    coefficient: BigInt,
    scale: u32,
}

fn ten(power: u32) -> BigInt {
    BigInt::from(10).pow(power)
}

impl Exact {
    fn add(self, rhs: Self) -> Self {
        let scale = self.scale.max(rhs.scale);
        let coefficient =
            self.coefficient * ten(scale - self.scale) + rhs.coefficient * ten(scale - rhs.scale);
        Self { coefficient, scale }
    }
    fn sub(self, rhs: Self) -> Self {
        self.add(Self {
            coefficient: -rhs.coefficient,
            scale: rhs.scale,
        })
    }
    fn mul(self, rhs: Self) -> Self {
        Self {
            coefficient: self.coefficient * rhs.coefficient,
            scale: self.scale + rhs.scale,
        }
    }
}

fn find<'a, 'b>(mut node: Option<Node<'a, 'b>>, path: &str) -> Option<Node<'a, 'b>> {
    for name in path.split('/') {
        node = node?
            .children()
            .find(|child| child.has_tag_name((NFE, name)));
    }
    node
}

fn children<'a, 'b>(node: Option<Node<'a, 'b>>, name: &str) -> Vec<Node<'a, 'b>> {
    node.into_iter()
        .flat_map(|node| {
            node.children()
                .filter(|child| child.has_tag_name((NFE, name)))
        })
        .collect()
}

fn value<'a>(node: Option<Node<'a, '_>>, path: &str) -> &'a str {
    find(node, path)
        .and_then(|child| child.text())
        .unwrap_or("")
}

fn decimal(node: Option<Node<'_, '_>>, path: &str) -> Exact {
    let raw = value(node, path);
    let unsigned = raw.trim_start_matches(['+', '-']);
    if unsigned.len() + 1 < raw.len()
        || unsigned.bytes().any(|b| !b.is_ascii_digit() && b != b'.')
        || unsigned.bytes().filter(|&b| b == b'.').count() > 1
    {
        return Exact::default();
    }
    let scale = raw
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len() as u32);
    let coefficient = raw.replace('.', "").parse().unwrap_or_default();
    Exact { coefficient, scale }
}

fn number(raw: &str) -> BigInt {
    raw.trim().parse().unwrap_or_default()
}

fn invalid_cnpj(raw: &str) -> bool {
    let text = raw.trim().as_bytes();
    if text.is_empty() {
        return false;
    }
    if text.len() != 14
        || text.iter().any(|b| !b.is_ascii_digit())
        || text.iter().all(|b| *b == text[0])
    {
        return true;
    }
    for size in [12, 13] {
        let weighted: usize = text[..size]
            .iter()
            .enumerate()
            .map(|(index, digit)| usize::from(*digit - b'0') * (2 + (size - index - 1) % 8))
            .sum();
        let remainder = weighted % 11;
        if usize::from(text[size] - b'0') != if remainder < 2 { 0 } else { 11 - remainder } {
            return true;
        }
    }
    false
}

/// Evaluate the captured deterministic business rules for an NF-e or NFC-e.
pub fn validate_nfe(xml: &str) -> io::Result<Vec<FiscalIssue>> {
    if xml.len() > 50 * 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "XML exceeds 50 MiB",
        ));
    }
    let doc =
        Document::parse(xml).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let root = doc.root_element();
    if !root.has_tag_name((NFE, "NFe")) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected NFe root",
        ));
    }
    let catalog = CATALOG
        .get_or_init(|| serde_json::from_str(include_str!("fiscal-rules.json")))
        .as_ref()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err.to_string()))?;
    let mut issues = Vec::new();
    let mut emit = |id: &str, index: Option<usize>, message: Option<&str>| {
        if let Some(issue) = catalog.rules.get(id) {
            let mut issue = issue.clone();
            if let Some(index) = index {
                if let Some(path) = issue.get_mut("path") {
                    *path = path.replace("%d", &index.to_string());
                }
            }
            if let Some(message) = message {
                if let Some(text) = issue.get_mut("message") {
                    *text = text.replace("%s", message);
                }
            }
            issues.push(issue);
        }
    };

    let info = find(Some(root), "infNFe");
    let items = children(info, "det");
    let ide = find(info, "ide");
    let emitter = find(info, "emit");
    let model = value(ide, "mod");
    let purpose = value(ide, "finNFe");
    let credit = value(ide, "tpNFCredito");
    let debit = value(ide, "tpNFDebito");
    let total = find(info, "total");
    let exclusive = model == "55" && value(emitter, "IE").is_empty();
    for (index, &item) in items.iter().enumerate() {
        let code = value(Some(item), "imposto/IBSCBS/cClassTrib");
        if catalog.fuel_codes.contains(code.trim()) && find(Some(item), "prod/comb").is_none() {
            emit("LA01-30", Some(index), Some(code));
        }
    }
    if model == "65" {
        for (index, &item) in items.iter().enumerate() {
            if !value(Some(item), "prod/tpCredPresIBSZFM").trim().is_empty() {
                emit("I05k-10", Some(index), None);
            }
        }
    }
    let has_item_total = items
        .iter()
        .any(|&item| find(Some(item), "imposto/IBSCBS/gTribSN").is_some());
    let tribute = find(total, "IBSCBSTot/gTribSN");
    if has_item_total && tribute.is_none() {
        emit("W59h-10", None, None);
    }
    if !has_item_total && tribute.is_some() {
        emit("W59h-20", None, None);
    }
    if tribute.is_some() {
        for (id, tax) in [("W59i-10", "IBS"), ("W59j-10", "CBS")] {
            let path = format!("imposto/IBSCBS/gTribSN/g{tax}SN/v{tax}SN");
            let sum = items.iter().fold(Exact::default(), |acc, &item| {
                acc.add(decimal(Some(item), &path))
            });
            if sum
                .sub(decimal(tribute, &format!("v{tax}SN")))
                .coefficient
                .sign()
                != Sign::NoSign
            {
                emit(id, None, None);
            }
        }
    }
    let references = children(ide, "NFref").len();
    let item_reference = items
        .iter()
        .any(|&item| find(Some(item), "DFeReferenciado").is_some());
    if model == "55"
        && references > 1
        && (matches!(purpose, "2" | "4") || matches!(credit, "01" | "03" | "04"))
    {
        emit("B25-40", None, None);
    }
    if model == "55" && purpose == "4" && (references > 0) == item_reference {
        emit("VC02-14", None, None);
    }
    let mut seen_refs = HashSet::new();
    let mut first_key = "";
    for (index, &item) in items.iter().enumerate() {
        let reference = find(Some(item), "DFeReferenciado");
        if reference.is_none() {
            continue;
        }
        let key = value(reference, "chaveAcesso");
        let item_number = find(reference, "nItem").map(|item| number(item.text().unwrap_or("")));
        let missing_number = item_number.is_none();
        if !seen_refs.insert((key, item_number)) {
            emit("VC02-20", Some(index), None);
        }
        if first_key.is_empty() {
            first_key = key;
        } else if key != first_key && !matches!(debit, "03" | "07") && purpose != "4" {
            emit("VC02-30", Some(index), None);
        }
        if debit != "03" && missing_number {
            emit("VC03-20", Some(index), None);
        }
    }
    let mut payment_numbers = HashSet::new();
    let mut transaction_ids = HashSet::new();
    for (index, payment) in children(find(info, "gPgtoVinc"), "gPgto")
        .into_iter()
        .enumerate()
    {
        if !payment_numbers.insert(number(payment.attribute("nPag").unwrap_or(""))) {
            emit("YC03-10", Some(index), None);
        }
        if !transaction_ids.insert(payment.attribute("idTransacao").unwrap_or("")) {
            emit("YC04-20", Some(index), None);
        }
        if invalid_cnpj(value(Some(payment), "CNPJReceb")) {
            emit("YC06-10", Some(index), None);
        }
    }
    if model == "65" && value(emitter, "IE").is_empty() {
        emit("C17-42", None, None);
    }
    if exclusive {
        if value(emitter, "CNPJ").is_empty() {
            emit("C17-43", None, None);
        }
        if !value(emitter, "IEST").is_empty() {
            emit("C18-50", None, None);
        }
        for (index, &item) in items.iter().enumerate() {
            let item = Some(item);
            if purpose != "4"
                && credit != "03"
                && (find(item, "imposto/ICMS").is_some()
                    || find(item, "imposto/ICMSUFDest").is_some())
            {
                emit("N01-10", Some(index), None);
            }
            if find(item, "imposto/IBSCBS").is_none() {
                emit("UB12-11", Some(index), None);
            }
        }
    }
    if purpose == "1" {
        for (index, &item) in items.iter().enumerate() {
            let product = find(Some(item), "prod");
            if find(product, "vProdLiq").is_none() || find(product, "vUnComLiq").is_none() {
                continue;
            }
            let diff = decimal(product, "vProdLiq")
                .sub(decimal(product, "vUnComLiq").mul(decimal(product, "qCom")));
            if diff.coefficient.magnitude() * 100u32 > *ten(diff.scale).magnitude() {
                emit("I11c-20", Some(index), None);
            }
        }
    }
    for (index, &item) in items.iter().enumerate() {
        if find(Some(item), "imposto/ICMS/ICMSPrevistoPagtoAntecip").is_none() {
            continue;
        }
        if model == "65" {
            emit("NB01-10", Some(index), None);
        }
        if model == "55" && debit != "06" && value(ide, "gCompraGov/tpOperGov") != "4" {
            emit("NB01-20", Some(index), None);
        }
    }
    let net_items: Vec<_> = items
        .into_iter()
        .filter(|&item| find(Some(item), "prod/vProdLiq").is_some())
        .collect();
    let net_total = find(total, "vProdLiqTot");
    if !net_items.is_empty() && net_total.is_none() {
        emit("W01a-10", None, None);
    }
    if net_total.is_some() {
        let sum = net_items.into_iter().fold(Exact::default(), |acc, item| {
            acc.add(decimal(Some(item), "prod/vProdLiq"))
        });
        if sum.sub(decimal(total, "vProdLiqTot")).coefficient.sign() != Sign::NoSign {
            emit("W01a-20", None, None);
        }
    }
    Ok(issues)
}
