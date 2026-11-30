import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { DOMImplementation, DOMParser, XMLSerializer, type Document, type Element } from "@xmldom/xmldom";

export type XmlLayouts = Record<string, readonly (readonly [field: string, tag: string, type: string, repeated: boolean])[]>;
type NativeModel = object;
const xmlns = "http://www.w3.org/2000/xmlns/";
const maxSize = 50 * 1024 * 1024;
const serializer = new XMLSerializer();

export function parseDocument(xml: string): Document {
  if (Buffer.byteLength(xml) > maxSize) throw new Error("XML exceeds 50 MiB");
  if (xml.includes("\0") || /<!DOCTYPE|<!ENTITY/i.test(xml)) throw new Error("DTD and entity declarations are prohibited");
  return new DOMParser({ onError: (level, message) => { if (level !== "warning") throw new Error(message); } }).parseFromString(xml, "application/xml");
}

function splitName(name: string): [string | null, string] {
  const separator = name.indexOf(" ");
  return separator < 0 ? [null, name] : [name.substring(0, separator) || null, name.substring(separator + 1)];
}

function nameOf(element: Element): string {
  return element.namespaceURI ? "{" + element.namespaceURI + "}" + element.localName : element.localName ?? element.tagName;
}

function fromQName(name: string): [string | null, string] {
  const end = name.indexOf("}");
  return name.startsWith("{") && end > 0 ? [name.substring(1, end), name.substring(end + 1)] : [null, name];
}

function rootName(layouts: XmlLayouts, model: string): string {
  const root = layouts[model]?.find(([field]) => field === "XMLName");
  if (!root) throw new TypeError("Not a registered XML root: " + model);
  return root[1];
}

function elementChildren(node: Element): Element[] {
  return Array.from(node.childNodes).filter(child => child.nodeType === 1) as Element[];
}

function attributes(node: Element) {
  return Array.from(node.attributes).filter(attribute => attribute.namespaceURI !== xmlns)
    .map(attribute => ({ Name: attribute.namespaceURI ? "{" + attribute.namespaceURI + "}" + attribute.localName : attribute.name, Value: attribute.value }));
}

function inner(node: Element): string {
  return Array.from(node.childNodes).map(child => serializer.serializeToString(child)).join("");
}

function decode(node: Element, model: string, layouts: XmlLayouts): unknown {
  if (model === "RawElement") return { XmlName: nameOf(node), Attrs: attributes(node), InnerXML: inner(node) };
  if (!layouts[model]) return node.textContent ?? "";
  const value: Record<string, unknown> = {};
  const seenChildren = new Set<Element>();
  const seenAttrs = new Set<string>();
  const children = elementChildren(node);
  for (const [field, tag, type, repeated] of layouts[model]) {
    const [name, ...options] = tag.split(",");
    if (field === "XMLName") value[field] = nameOf(node);
    else if (!tag) value[field] = decode(node, type, layouts);
    else if (options.includes("chardata")) value[field] = Array.from(node.childNodes).filter(n => n.nodeType === 3 || n.nodeType === 4).map(n => n.nodeValue).join("");
    else if (options.includes("innerxml")) value[field] = inner(node);
    else if (options.includes("any")) continue;
    else if (options.includes("attr")) {
      const [ns, local] = splitName(name);
      seenAttrs.add(ns ? "{" + ns + "}" + local : local);
      if (node.hasAttributeNS(ns, local)) value[field] = node.getAttributeNS(ns, local);
    } else {
      const [ns, local] = splitName(name);
      const matches = children.filter(child => child.namespaceURI === ns && child.localName === local);
      for (const child of matches) seenChildren.add(child);
      if (repeated) value[field] = matches.map(child => decode(child, type, layouts));
      else if (matches[0]) value[field] = decode(matches[0], type, layouts);
    }
  }
  for (const [field, tag, type] of layouts[model]) {
    if (tag.startsWith(",any,attr")) value[field] = attributes(node).filter(attribute => !seenAttrs.has(attribute.Name));
    else if (tag.startsWith(",any")) value[field] = children.filter(child => !seenChildren.has(child)).map(child => decode(child, type, layouts));
  }
  return value;
}

function setAttributes(node: Element, pairs: { Name: string; Value: string }[]) {
  for (const { Name, Value } of pairs) {
    const [ns, local] = fromQName(Name);
    node.setAttributeNS(ns, local, Value);
  }
}

function appendInner(node: Element, markup: string) {
  const wrapper = parseDocument("<fragment>" + markup + "</fragment>").documentElement;
  const document = node.ownerDocument;
  if (!wrapper || !document) throw new Error("Missing fragment or owner document");
  for (const child of Array.from(wrapper.childNodes)) node.appendChild(document.importNode(child, true));
}

function encode(node: Element, model: string, value: unknown, layouts: XmlLayouts) {
  const document = node.ownerDocument;
  if (!document) throw new Error("Missing owner document");
  if (model === "RawElement") {
    const raw = value as { Attrs: { Name: string; Value: string }[]; InnerXML: string };
    setAttributes(node, raw.Attrs);
    appendInner(node, raw.InnerXML);
    return;
  }
  if (!layouts[model]) {
    node.appendChild(document.createTextNode(String(value)));
    return;
  }
  for (const [field, tag, type, repeated] of layouts[model]) {
    const data = (value as Record<string, unknown>)[field];
    if (field === "XMLName" || data == null) continue;
    const [name, ...options] = tag.split(",");
    if (!tag) encode(node, type, data, layouts);
    else if (options.includes("chardata")) node.appendChild(document.createTextNode(String(data)));
    else if (options.includes("innerxml")) appendInner(node, String(data));
    else if (options.includes("attr")) {
      if (options.includes("any")) setAttributes(node, data as { Name: string; Value: string }[]);
      else {
        const [ns, local] = splitName(name);
        node.setAttributeNS(ns, local, String(data));
      }
    } else {
      for (const item of repeated ? data as unknown[] : [data]) {
        const [ns, local] = options.includes("any") || type === "RawElement"
          ? fromQName((item as { XmlName: string }).XmlName) : splitName(name);
        const child = document.createElementNS(ns, local);
        encode(child, type, item, layouts);
        node.appendChild(child);
      }
    }
  }
}

function validate(schemaPath: string, data: string): Promise<void> {
  return new Promise((success, fail) => {
    const tool = spawn("xmllint", ["--nonet", "--noout", "--schema", resolve(schemaPath), "-"], { timeout: 30_000 });
    let diagnostic = "";
    tool.stderr.setEncoding("utf8").on("data", chunk => { diagnostic += chunk; });
    tool.once("error", fail);
    tool.stdin.once("error", fail);
    tool.once("close", code => code === 0 ? success() : fail(new Error(diagnostic || "XSD validation failed")));
    tool.stdin.end(data, "utf8");
  });
}

export function xmlCodec<T extends NativeModel>(layouts: XmlLayouts, model: string) {
  const [namespace, local] = splitName(rootName(layouts, model));
  return {
    async parse(schemaPath: string, xml: string): Promise<T> {
      const element = parseDocument(xml).documentElement;
      if (!element || element.localName !== local || element.namespaceURI !== namespace)
        throw new Error("Unexpected XML root");
      await validate(schemaPath, xml);
      return decode(element, model, layouts) as T;
    },
    async marshal(schemaPath: string, value: T): Promise<string> {
      const document = new DOMImplementation().createDocument(namespace, local, null);
      encode(document.documentElement!, model, value, layouts);
      const xml = serializer.serializeToString(document);
      parseDocument(xml);
      await validate(schemaPath, xml);
      return xml;
    },
  };
}
