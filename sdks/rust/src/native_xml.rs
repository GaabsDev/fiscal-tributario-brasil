use roxmltree::{Document, Node};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

type Layouts = BTreeMap<String, Vec<(String, String, String, bool)>>;
const MAX_XML: usize = 50 * 1024 * 1024;
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

fn invalid(error: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

fn tree(xml: &str) -> io::Result<Document<'_>> {
    if xml.len() > MAX_XML {
        return Err(invalid("XML exceeds 50 MiB"));
    }
    Document::parse(xml).map_err(invalid)
}

fn qualified(namespace: Option<&str>, name: &str) -> String {
    namespace.map_or_else(|| name.to_owned(), |ns| format!("{{{ns}}}{name}"))
}

fn split_xml_tag(tag: &str) -> (Option<&str>, &str) {
    tag.split_once(' ').map_or((None, tag), |(ns, name)| {
        ((!ns.is_empty()).then_some(ns), name)
    })
}

fn split_qname(name: &str) -> (Option<&str>, &str) {
    name.strip_prefix('{')
        .and_then(|name| name.split_once('}'))
        .map_or((None, name), |(ns, local)| (Some(ns), local))
}

fn qname(node: Node<'_, '_>) -> String {
    let tag = node.tag_name();
    qualified(tag.namespace(), tag.name())
}

fn text(node: Node<'_, '_>) -> String {
    node.children()
        .filter(Node::is_text)
        .filter_map(|child| child.text())
        .collect()
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn inner(node: Node<'_, '_>, xml: &str) -> String {
    let first = node.first_child();
    let last = node.last_child();
    match (first, last) {
        (Some(start), Some(end)) => xml[start.range().start..end.range().end].to_owned(),
        _ => String::new(),
    }
}

fn attributes(node: Node<'_, '_>) -> Vec<(String, String)> {
    node.attributes()
        .map(|attribute| {
            (
                qualified(attribute.namespace(), attribute.name()),
                attribute.value().to_owned(),
            )
        })
        .collect()
}

fn decode(node: Node<'_, '_>, model: &str, layouts: &Layouts, xml: &str) -> Value {
    if model == "RawElement" {
        return json!({"XmlName":qname(node), "Attrs":attributes(node), "InnerXML":inner(node, xml),
            "Namespaces":node.namespaces().map(|ns| (ns.name().unwrap_or(""), ns.uri())).collect::<Vec<_>>()});
    }
    let Some(fields) = layouts.get(model) else {
        return Value::String(text(node));
    };
    let mut result = Map::new();
    let mut seen_attributes = HashSet::new();
    let mut seen_children = HashSet::new();
    for (field, tag, target, repeated) in fields {
        let parts: Vec<&str> = tag.split(',').collect();
        let (ns, name) = split_xml_tag(parts[0]);
        let value = if field == "XMLName" {
            Value::String(qname(node))
        } else if tag.is_empty() {
            decode(node, target, layouts, xml)
        } else if parts.contains(&"chardata") {
            Value::String(text(node))
        } else if parts.contains(&"innerxml") {
            json!({"markup":inner(node, xml), "namespaces":node.namespaces().map(|ns| (ns.name().unwrap_or(""), ns.uri())).collect::<Vec<_>>()})
        } else if parts.contains(&"any") {
            continue;
        } else if parts.contains(&"attr") {
            seen_attributes.insert(qualified(ns, name));
            node.attributes()
                .find(|a| a.namespace() == ns && a.name() == name)
                .map_or(Value::Null, |a| Value::String(a.value().to_owned()))
        } else {
            let found: Vec<_> = node
                .children()
                .filter(Node::is_element)
                .filter(|child| {
                    child.tag_name().namespace() == ns && child.tag_name().name() == name
                })
                .collect();
            seen_children.extend(found.iter().map(Node::id));
            if *repeated {
                Value::Array(
                    found
                        .into_iter()
                        .map(|n| decode(n, target, layouts, xml))
                        .collect(),
                )
            } else {
                found
                    .first()
                    .map_or(Value::Null, |n| decode(*n, target, layouts, xml))
            }
        };
        result.insert(field.clone(), value);
    }
    for (field, tag, target, _) in fields {
        if tag.starts_with(",any,attr") {
            result.insert(
                field.clone(),
                json!(attributes(node)
                    .into_iter()
                    .filter(|(key, _)| !seen_attributes.contains(key))
                    .collect::<Vec<_>>()),
            );
        } else if tag.starts_with(",any") {
            result.insert(
                field.clone(),
                Value::Array(
                    node.children()
                        .filter(Node::is_element)
                        .filter(|child| !seen_children.contains(&child.id()))
                        .map(|n| decode(n, target, layouts, xml))
                        .collect(),
                ),
            );
        }
    }
    Value::Object(result)
}

#[derive(Default)]
struct Content {
    attributes: BTreeMap<String, String>,
    namespaces: BTreeMap<String, String>,
    body: String,
}

fn pairs(value: &Value) -> io::Result<Vec<(String, String)>> {
    serde_json::from_value(value.clone()).map_err(invalid)
}

fn string(value: &Value) -> io::Result<&str> {
    value.as_str().ok_or_else(|| invalid("Expected XML text"))
}

fn content(model: &str, value: &Value, layouts: &Layouts, data: &mut Content) -> io::Result<()> {
    if model == "RawElement" {
        data.attributes.extend(pairs(&value["Attrs"])?);
        data.namespaces.extend(pairs(&value["Namespaces"])?);
        data.body.push_str(string(&value["InnerXML"])?);
        return Ok(());
    }
    let Some(fields) = layouts.get(model) else {
        data.body.push_str(&escape(string(value)?));
        return Ok(());
    };
    for (field, tag, target, repeated) in fields {
        if field == "XMLName" || value[field].is_null() {
            continue;
        }
        let field_value = &value[field];
        let parts: Vec<&str> = tag.split(',').collect();
        let (ns, name) = split_xml_tag(parts[0]);
        if tag.is_empty() {
            content(target, field_value, layouts, data)?;
        } else if parts.contains(&"innerxml") {
            data.namespaces.extend(pairs(&field_value["namespaces"])?);
            data.body.push_str(string(&field_value["markup"])?);
        } else if parts.contains(&"chardata") {
            data.body.push_str(&escape(string(field_value)?));
        } else if parts.contains(&"attr") {
            if parts.contains(&"any") {
                data.attributes.extend(pairs(field_value)?);
            } else {
                data.attributes
                    .insert(qualified(ns, name), string(field_value)?.to_owned());
            }
        } else {
            let items = if *repeated {
                field_value
                    .as_array()
                    .ok_or_else(|| invalid("Expected repeated XML elements"))?
                    .as_slice()
            } else {
                std::slice::from_ref(field_value)
            };
            for item in items {
                let (element_ns, element_name) = if target == "RawElement" {
                    split_qname(string(&item["XmlName"])?)
                } else {
                    (ns, name)
                };
                emit(
                    &mut data.body,
                    element_ns,
                    element_name,
                    target,
                    item,
                    layouts,
                )?;
            }
        }
    }
    Ok(())
}

fn emit(
    out: &mut String,
    ns: Option<&str>,
    name: &str,
    model: &str,
    value: &Value,
    layouts: &Layouts,
) -> io::Result<()> {
    let mut data = Content::default();
    content(model, value, layouts, &mut data)?;
    let prefix = if data
        .namespaces
        .get("")
        .is_some_and(|default| Some(default.as_str()) != ns)
        && ns.is_some()
    {
        let mut alias = "fiscal".to_string();
        while data.namespaces.contains_key(&alias) {
            alias.push('_');
        }
        data.namespaces
            .insert(alias.clone(), ns.unwrap_or_default().to_owned());
        format!("{alias}:")
    } else {
        data.namespaces
            .entry(String::new())
            .or_insert_with(|| ns.unwrap_or_default().to_owned());
        String::new()
    };
    write!(out, "<{prefix}{name}").unwrap();
    let mut rendered_attrs = Vec::new();
    for (index, (key, value)) in data.attributes.iter().enumerate() {
        let (attr_ns, local) = split_qname(key);
        let attr_prefix = match attr_ns {
            None => String::new(),
            Some(XML_NS) => "xml:".into(),
            Some(uri) => {
                let mut alias = format!("a{index}");
                while data.namespaces.contains_key(&alias) {
                    alias.push('_');
                }
                data.namespaces.insert(alias.clone(), uri.to_owned());
                format!("{alias}:")
            }
        };
        rendered_attrs.push((attr_prefix, local, value));
    }
    for (namespace_prefix, uri) in data.namespaces {
        if namespace_prefix == "xml" {
            continue;
        }
        if namespace_prefix.is_empty() {
            write!(out, " xmlns=\"{}\"", escape(&uri)).unwrap();
        } else {
            write!(out, " xmlns:{namespace_prefix}=\"{}\"", escape(&uri)).unwrap();
        }
    }
    for (prefix, local, value) in rendered_attrs {
        write!(out, " {prefix}{local}=\"{}\"", escape(value)).unwrap();
    }
    write!(out, ">{}</{prefix}{name}>", data.body).unwrap();
    Ok(())
}

fn validate(schema: &Path, xml: &str) -> io::Result<()> {
    let mut process = Command::new("xmllint")
        .args(["--nonet", "--noout", "--schema"])
        .arg(std::path::absolute(schema)?)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = process
        .stdin
        .take()
        .ok_or_else(|| invalid("Missing validator input"))?;
    let writer = std::thread::scope(|scope| {
        let sender = scope.spawn(|| input.write_all(xml.as_bytes()).map(|_| drop(input)));
        let result = process.wait_with_output();
        let written = sender
            .join()
            .map_err(|_| invalid("XML validator input failed"))?;
        result.and_then(|output| {
            if output.status.success() {
                written
            } else {
                Err(invalid(String::from_utf8_lossy(&output.stderr)))
            }
        })
    });
    writer
}

fn root<'a>(layouts: &'a Layouts, model: &str) -> io::Result<(Option<&'a str>, &'a str)> {
    layouts
        .get(model)
        .and_then(|fields| fields.iter().find(|(name, _, _, _)| name == "XMLName"))
        .map(|(_, tag, _, _)| split_xml_tag(tag))
        .ok_or_else(|| invalid("Unknown XML root model"))
}

/// Parse and validate XML into a generated Rust type.
pub fn parse_xml<T: XmlValue>(
    layouts_json: &str,
    model: &str,
    schema: impl AsRef<Path>,
    xml: &str,
) -> io::Result<T> {
    let layouts = serde_json::from_str(layouts_json).map_err(invalid)?;
    let (ns, name) = root(&layouts, model)?;
    let doc = tree(xml)?;
    let element = doc.root_element();
    if element.tag_name().namespace() != ns || element.tag_name().name() != name {
        return Err(invalid("Unexpected XML root"));
    }
    validate(schema.as_ref(), xml)?;
    T::read_value(&decode(element, model, &layouts, xml))
}

/// Serialize and validate XML from a generated Rust type.
pub fn marshal_xml<T: XmlValue>(
    layouts_json: &str,
    model: &str,
    schema: impl AsRef<Path>,
    value: &T,
) -> io::Result<String> {
    let layouts = serde_json::from_str(layouts_json).map_err(invalid)?;
    let (ns, name) = root(&layouts, model)?;
    let mut xml = String::new();
    emit(&mut xml, ns, name, model, &value.write_value(), &layouts)?;
    tree(&xml)?;
    validate(schema.as_ref(), &xml)?;
    Ok(xml)
}

#[derive(Debug, Clone, Default)]
pub struct XmlFragment {
    pub markup: String,
    pub namespaces: Vec<(String, String)>,
}

/// Conversion between a generated model and the XML codec's in-memory values.
pub trait XmlValue: Sized {
    fn read_value(value: &Value) -> io::Result<Self>;
    fn write_value(&self) -> Value;
}

impl XmlValue for String {
    fn read_value(value: &Value) -> io::Result<Self> {
        string(value).map(str::to_owned)
    }

    fn write_value(&self) -> Value {
        Value::String(self.clone())
    }
}

impl<T: XmlValue> XmlValue for Vec<T> {
    fn read_value(value: &Value) -> io::Result<Self> {
        value
            .as_array()
            .ok_or_else(|| invalid("Expected XML list"))?
            .iter()
            .map(T::read_value)
            .collect()
    }

    fn write_value(&self) -> Value {
        Value::Array(self.iter().map(T::write_value).collect())
    }
}

impl<T: XmlValue> XmlValue for Option<Box<T>> {
    fn read_value(value: &Value) -> io::Result<Self> {
        if value.is_null() {
            Ok(None)
        } else {
            T::read_value(value).map(|value| Some(Box::new(value)))
        }
    }

    fn write_value(&self) -> Value {
        self.as_deref().map_or(Value::Null, T::write_value)
    }
}

impl XmlValue for (String, String) {
    fn read_value(value: &Value) -> io::Result<Self> {
        serde_json::from_value(value.clone()).map_err(invalid)
    }

    fn write_value(&self) -> Value {
        json!(self)
    }
}

impl XmlValue for XmlFragment {
    fn read_value(value: &Value) -> io::Result<Self> {
        Ok(Self {
            markup: XmlValue::read_value(&value["markup"])?,
            namespaces: XmlValue::read_value(&value["namespaces"])?,
        })
    }

    fn write_value(&self) -> Value {
        json!({"markup":self.markup, "namespaces":self.namespaces})
    }
}
