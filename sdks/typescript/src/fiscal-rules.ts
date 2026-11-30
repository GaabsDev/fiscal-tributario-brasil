import fiscalCatalog from "./fiscal-rules.json" with { type: "json" };
import { type Element } from "@xmldom/xmldom";
import { parseDocument } from "./native-xml.js";

type Issue = Record<string, string>;
type RuleCatalog = { rules: Record<string, Issue>; fuel_codes: string[] };
type Decimal = { coefficient: bigint; scale: number };
const nfe = "http://www.portalfiscal.inf.br/nfe";
const zero = { coefficient: 0n, scale: 0 };
const catalog: RuleCatalog = fiscalCatalog;

function children(node: Element | undefined, name: string): Element[] {
  return node ? Array.from(node.childNodes).filter(
    (child): child is Element => child.nodeType === 1 && (child as Element).namespaceURI === nfe && (child as Element).localName === name,
  ) : [];
}

function all(node: Element | undefined, path: string): Element[] {
  const names = path.split("/");
  const leaf = names.pop()!;
  for (const name of names) node = children(node, name)[0];
  return children(node, leaf);
}

function find(node: Element | undefined, path: string): Element | undefined {
  return all(node, path)[0];
}

function value(node: Element | undefined, path: string): string {
  return find(node, path)?.textContent ?? "";
}

function decimal(node: Element | undefined, path: string): Decimal {
  const raw = value(node, path);
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$/.test(raw)) return zero;
  return { coefficient: BigInt(raw.replace(".", "")), scale: raw.split(".")[1]?.length ?? 0 };
}

function add(a: Decimal, b: Decimal): Decimal {
  const scale = Math.max(a.scale, b.scale);
  return { coefficient: a.coefficient * 10n ** BigInt(scale - a.scale) + b.coefficient * 10n ** BigInt(scale - b.scale), scale };
}

function number(raw: string): bigint {
  return /^[+-]?\d+$/.test(raw.trim()) ? BigInt(raw.trim()) : 0n;
}

function invalidCnpj(raw: string): boolean {
  const text = raw.trim();
  if (!text) return false;
  if (!/^[0-9]{14}$/.test(text) || new Set(text).size === 1) return true;
  for (const size of [12, 13]) {
    let weighted = 0;
    for (let index = 0; index < size; index++) {
      weighted += Number(text[index]) * (2 + (size - index - 1) % 8);
    }
    const remainder = weighted % 11;
    if (Number(text[size]) !== (remainder < 2 ? 0 : 11 - remainder)) return true;
  }
  return false;
}

/** Evaluate the rules generated from the official NF-e/NFC-e catalog. */
export function validateNFe(xml: string): Issue[] {
  const root = parseDocument(xml).documentElement;
  if (!root || root.namespaceURI !== nfe || root.localName !== "NFe") throw new Error("Expected NFe root");
  const config = catalog;
  const issues: Issue[] = [];
  const emit = (id: string, index?: number, messageValue?: string) => {
    if (!Object.hasOwn(config.rules, id)) return;
    const issue = { ...config.rules[id] };
    if (index !== undefined) issue.path = issue.path.replace("%d", String(index));
    if (messageValue !== undefined) issue.message = issue.message.replace("%s", () => messageValue);
    issues.push(issue);
  };
  const info = find(root, "infNFe");
  const items = all(info, "det");
  const ide = find(info, "ide");
  const emitter = find(info, "emit");
  const model = value(ide, "mod"), purpose = value(ide, "finNFe");
  const credit = value(ide, "tpNFCredito"), debit = value(ide, "tpNFDebito");
  const total = find(info, "total");
  const exclusive = model === "55" && value(emitter, "IE") === "";
  const fuel = new Set(config.fuel_codes);
  items.forEach((item, index) => {
    const code = value(item, "imposto/IBSCBS/cClassTrib");
    if (fuel.has(code.trim()) && !find(item, "prod/comb")) emit("LA01-30", index, code);
  });
  if (model === "65") items.forEach((item, index) => {
    if (value(item, "prod/tpCredPresIBSZFM").trim()) emit("I05k-10", index);
  });
  const hasItemTotal = items.some(item => find(item, "imposto/IBSCBS/gTribSN"));
  const tribute = find(total, "IBSCBSTot/gTribSN");
  if (hasItemTotal && !tribute) emit("W59h-10");
  if (!hasItemTotal && tribute) emit("W59h-20");
  if (tribute) for (const [code, name] of [["W59i-10", "IBS"], ["W59j-10", "CBS"]]) {
    const path = "imposto/IBSCBS/gTribSN/g" + name + "SN/v" + name + "SN";
    const sum = items.reduce((acc, item) => add(acc, decimal(item, path)), zero);
    const expected = decimal(tribute, "v" + name + "SN");
    if (add(sum, { ...expected, coefficient: -expected.coefficient }).coefficient !== 0n) emit(code);
  }
  const headers = all(ide, "NFref");
  if (model === "55" && headers.length > 1 && (["2", "4"].includes(purpose) || ["01", "03", "04"].includes(credit))) emit("B25-40");
  if (model === "55" && purpose === "4" && Boolean(headers.length) === items.some(item => find(item, "DFeReferenciado"))) emit("VC02-14");
  const seenRefs = new Set<string>();
  let firstKey = "";
  items.forEach((item, index) => {
    const ref = find(item, "DFeReferenciado");
    if (!ref) return;
    const key = value(ref, "chaveAcesso");
    const itemNo = find(ref, "nItem");
    const identity = itemNo ? key + "/" + number(itemNo.textContent ?? "") : key;
    if (seenRefs.has(identity)) emit("VC02-20", index);
    seenRefs.add(identity);
    if (!firstKey) firstKey = key;
    else if (key !== firstKey && !["03", "07"].includes(debit) && purpose !== "4") emit("VC02-30", index);
    if (debit !== "03" && !itemNo) emit("VC03-20", index);
  });
  const seenNumbers = new Set<bigint>();
  const seenTransactions = new Set<string>();
  all(info, "gPgtoVinc/gPgto").forEach((payment, index) => {
    const nPag = number(payment.getAttribute("nPag") ?? "");
    const id = payment.getAttribute("idTransacao") ?? "";
    if (seenNumbers.has(nPag)) emit("YC03-10", index);
    seenNumbers.add(nPag);
    if (seenTransactions.has(id)) emit("YC04-20", index);
    seenTransactions.add(id);
    if (invalidCnpj(value(payment, "CNPJReceb"))) emit("YC06-10", index);
  });
  if (model === "65" && value(emitter, "IE") === "") emit("C17-42");
  if (exclusive) {
    if (!value(emitter, "CNPJ")) emit("C17-43");
    if (value(emitter, "IEST")) emit("C18-50");
    items.forEach((item, index) => {
      if (purpose !== "4" && credit !== "03" && (find(item, "imposto/ICMS") || find(item, "imposto/ICMSUFDest"))) emit("N01-10", index);
      if (!find(item, "imposto/IBSCBS")) emit("UB12-11", index);
    });
  }
  if (purpose === "1") items.forEach((item, index) => {
    const product = find(item, "prod");
    if (!find(product, "vProdLiq") || !find(product, "vUnComLiq")) return;
    const unit = decimal(product, "vUnComLiq"), quantity = decimal(product, "qCom");
    const diff = add(decimal(product, "vProdLiq"), { coefficient: -unit.coefficient * quantity.coefficient, scale: unit.scale + quantity.scale });
    const absolute = diff.coefficient < 0n ? -diff.coefficient : diff.coefficient;
    if (absolute * 100n > 10n ** BigInt(diff.scale)) emit("I11c-20", index);
  });
  items.forEach((item, index) => {
    if (!find(item, "imposto/ICMS/ICMSPrevistoPagtoAntecip")) return;
    if (model === "65") emit("NB01-10", index);
    if (model === "55" && debit !== "06" && value(ide, "gCompraGov/tpOperGov") !== "4") emit("NB01-20", index);
  });
  const netItems = items.filter(item => find(item, "prod/vProdLiq"));
  if (netItems.length && !find(total, "vProdLiqTot")) emit("W01a-10");
  if (find(total, "vProdLiqTot")) {
    const expected = decimal(total, "vProdLiqTot");
    const sum = netItems.reduce((acc, item) => add(acc, decimal(item, "prod/vProdLiq")), zero);
    if (add(sum, { ...expected, coefficient: -expected.coefficient }).coefficient !== 0n) emit("W01a-20");
  }
  return issues;
}
