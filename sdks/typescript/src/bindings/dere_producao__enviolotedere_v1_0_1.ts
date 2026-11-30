export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TEventoDere {
    ID: ID;
    Any: ReadonlyArray<RawElement>;
}
export type ID = string;
export type String = string;
export interface DeREContentLoteEventosIdeContrib {
    NrInsc: string;
}
export interface DeREContentLoteEventosEventos {
    Evento: ReadonlyArray<TEventoDere>;
}
export interface DeREContentLoteEventos {
    IdeContrib: DeREContentLoteEventosIdeContrib;
    Eventos: DeREContentLoteEventosEventos;
}
export interface DeREContent {
    LoteEventos: DeREContentLoteEventos;
}
export interface DeRE {
    XMLName: string;
    Content: DeREContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"DeRE":[["XMLName","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["LoteEventos","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 loteEventos","DeREContentLoteEventos",false]],"DeREContentLoteEventos":[["IdeContrib","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 ideContrib","DeREContentLoteEventosIdeContrib",false],["Eventos","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 eventos","DeREContentLoteEventosEventos",false]],"DeREContentLoteEventosEventos":[["Evento","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 evento,omitempty","TEventoDere",true]],"DeREContentLoteEventosIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 nrInsc","string",false]],"TEventoDere":[["ID","id,attr","ID",false],["Any",",any","RawElement",true]]};
