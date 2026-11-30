"""Native XML codecs for the generated fiscal models."""

from dataclasses import fields, is_dataclass
from functools import lru_cache
from pathlib import Path
from types import UnionType
from typing import TypeVar, get_args, get_origin, get_type_hints
from xml.sax.saxutils import escape

from lxml import etree

T = TypeVar("T")
_MAX_XML = 50 * 1024 * 1024


def _parser():
    return etree.XMLParser(resolve_entities=False, load_dtd=False, no_network=True)


def _read_xml(data: bytes):
    if len(data) > _MAX_XML:
        raise ValueError("XML exceeds 50 MiB")
    node = etree.fromstring(data, parser=_parser())
    if node.getroottree().docinfo.doctype:
        raise ValueError("DTD declarations are not supported")
    return node


@lru_cache(maxsize=128)
def _layout(model):
    types = get_type_hints(model)
    layout = []
    for field in fields(model):
        annotation = types[field.name]
        if get_origin(annotation) is UnionType:
            annotation = next(t for t in get_args(annotation) if t is not type(None))
        repeated = get_origin(annotation) is list
        if repeated:
            annotation = get_args(annotation)[0]
        tag, *options = field.metadata["xml"].split(",")
        layout.append((field.name, _qname(tag), options, annotation, repeated))
    return layout


def _qname(tag):
    namespace, separator, local = tag.partition(" ")
    return f"{{{namespace}}}{local}" if separator and namespace else local if separator else namespace


def _root(model):
    for field, name, _, _, _ in _layout(model):
        if field == "XMLName":
            return name
    raise TypeError(f"{model.__name__} is not a document root")


def _inner(node):
    return escape(node.text or "") + "".join(
        etree.tostring(child, encoding="unicode") for child in node
    )


def _from_element(node, model):
    if model is str:
        return node.text or ""
    if not is_dataclass(model):
        raise TypeError(f"Unsupported XML field type {model}")
    if not getattr(model, "__fiscal_raw_xml__", False):
        return _decode(node, model)
    return model(XmlName=node.tag, Attrs=list(node.attrib.items()), InnerXML=_inner(node))


def _decode(node, model):
    children = [child for child in node if isinstance(child.tag, str)]
    taken = set()
    named_attrs = set()
    values = {}
    for field, name, options, target, repeated in _layout(model):
        if field == "XMLName":
            values[field] = node.tag
        elif not name and not options:
            values[field] = _decode(node, target)
        elif "chardata" in options:
            values[field] = node.text or ""
        elif "innerxml" in options:
            values[field] = _inner(node)
        elif "attr" in options and "any" not in options:
            named_attrs.add(name)
            values[field] = node.get(name)
        elif "any" not in options:
            matches = [i for i, child in enumerate(children) if child.tag == name]
            taken.update(matches)
            decoded = [_from_element(children[i], target) for i in matches]
            values[field] = decoded if repeated else decoded[0] if decoded else None
    for field, _, options, target, _ in _layout(model):
        if "any" in options and "attr" in options:
            values[field] = [(key, value) for key, value in node.attrib.items() if key not in named_attrs]
        elif "any" in options:
            values[field] = [_from_element(child, target) for i, child in enumerate(children) if i not in taken]
    return model(**values)


def _append_inner(node, data):
    fragment = _read_xml(("<fragment>" + data + "</fragment>").encode())
    node.text = fragment.text
    node.extend(fragment)


def _subelement(parent, name, **options):
    if not name.startswith("{") and parent.nsmap.get(None):
        options["nsmap"] = {None: ""}
    return etree.SubElement(parent, name, **options)


def _append_value(parent, name, value):
    if not is_dataclass(value):
        _subelement(parent, name).text = value
    elif getattr(value, "__fiscal_raw_xml__", False):
        child = _subelement(parent, value.XmlName or name, attrib=dict(value.Attrs))
        _append_inner(child, value.InnerXML)
    else:
        _encode(_subelement(parent, name), value)


def _encode(node, document):
    for field, name, options, _, repeated in _layout(type(document)):
        value = getattr(document, field)
        if field == "XMLName" or value is None:
            continue
        if not name and not options:
            _encode(node, value)
        elif "chardata" in options:
            node.text = value
        elif "innerxml" in options:
            _append_inner(node, value)
        elif "attr" in options:
            if "any" in options:
                for key, text in value:
                    node.set(key, text)
            else:
                node.set(name, value)
        else:
            for item in value if repeated else (value,):
                _append_value(node, name, item)


def _validate(node, schema_path):
    # Resolve relative schema dependencies against the trusted local XSD.
    schema = etree.parse(str(Path(schema_path).resolve()), parser=_parser())
    if schema.docinfo.doctype:
        raise ValueError("DTD declarations are not supported")
    etree.XMLSchema(schema).assertValid(node)


def validate_xml(schema_path, xml_path):
    with Path(xml_path).open("rb") as document:
        node = _read_xml(document.read(_MAX_XML + 1))
    _validate(node, schema_path)


def parse_xml(schema_path, model: type[T], xml: bytes) -> T:
    """Validate a document against a local XSD and return its native model."""
    node = _read_xml(xml)
    expected = _root(model)
    if node.tag != expected:
        raise ValueError(f"Expected XML root {expected}, found {node.tag}")
    _validate(node, schema_path)
    return _decode(node, model)


def marshal_xml(schema_path, document) -> bytes:
    """Serialize a native document model and validate the generated XML."""
    name = _root(type(document))
    namespace = etree.QName(name).namespace
    root = etree.Element(name, nsmap={None: namespace} if namespace else None)
    _encode(root, document)
    _validate(root, schema_path)
    return etree.tostring(root, encoding="UTF-8")
