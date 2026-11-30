from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TEventoDere:
    ID: ID = field(metadata={"xml": "id,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})
ID = str
String = str

@dataclass(kw_only=True, slots=True)
class DeREContentLoteEventosIdeContrib:
    NrInsc: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 nrInsc"})

@dataclass(kw_only=True, slots=True)
class DeREContentLoteEventosEventos:
    Evento: list[TEventoDere] = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 evento,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentLoteEventos:
    IdeContrib: DeREContentLoteEventosIdeContrib = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 ideContrib"})
    Eventos: DeREContentLoteEventosEventos = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 eventos"})

@dataclass(kw_only=True, slots=True)
class DeREContent:
    LoteEventos: DeREContentLoteEventos = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 loteEventos"})

@dataclass(kw_only=True, slots=True)
class DeRE:
    XMLName: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 DeRE"})
    Content: DeREContent = field(metadata={"xml": ""})
