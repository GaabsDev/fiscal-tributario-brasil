export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface CanonicalizationMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type CryptoBinary = string;
export interface DSAKeyValueType {
    P?: CryptoBinary;
    Q?: CryptoBinary;
    G?: CryptoBinary;
    Y: CryptoBinary;
    J?: CryptoBinary;
    Seed?: CryptoBinary;
    PgenCounter?: CryptoBinary;
}
export interface DigestMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type DigestValueType = string;
export type HMACOutputLengthType = string;
export interface KeyInfoType {
    ID?: ID;
    InnerXML: string;
}
export interface KeyValueType {
    InnerXML: string;
}
export interface ManifestType {
    ID?: ID;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface ObjectType {
    ID?: ID;
    MimeType?: String;
    Encoding?: AnyURI;
    InnerXML: string;
}
export interface PGPDataType {
    InnerXML: string;
}
export interface RSAKeyValueType {
    Modulus: CryptoBinary;
    Exponent: CryptoBinary;
}
export interface ReferenceType {
    ID?: ID;
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
    DigestMethod: DigestMethodType;
    DigestValue: DigestValueType;
}
export interface RetrievalMethodType {
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
}
export interface SPKIDataType {
    InnerXML: string;
}
export interface SignatureMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface SignaturePropertiesType {
    ID?: ID;
    SignatureProperty: ReadonlyArray<SignaturePropertyType>;
}
export interface SignaturePropertyType {
    Target: AnyURI;
    ID?: ID;
    InnerXML: string;
}
export interface SignatureType {
    ID?: ID;
    SignedInfo: SignedInfoType;
    SignatureValue: SignatureValueType;
    KeyInfo?: KeyInfoType;
    Object: ReadonlyArray<ObjectType>;
}
export interface SignatureValueType {
    Value: Base64Binary;
    ID?: ID;
}
export interface SignedInfoType {
    ID?: ID;
    CanonicalizationMethod: CanonicalizationMethodType;
    SignatureMethod: SignatureMethodType;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface TransformType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface TransformsType {
    Transform: ReadonlyArray<TransformType>;
}
export interface X509DataType {
    InnerXML: string;
}
export interface X509IssuerSerialType {
    X509IssuerName: String;
    X509SerialNumber: Integer;
}
export type ID = string;
export type AnyURI = string;
export type Base64Binary = string;
export type Integer = string;
export type String = string;
export interface DeREContentEvtRetornoMensalIdeContrib {
    NrInsc: string;
}
export interface DeREContentEvtRetornoMensalIdeStatusOcorrencias {
    Codigo: string;
    Descricao: string;
    Tipo: string;
    Localizacao?: string;
}
export interface DeREContentEvtRetornoMensalIdeStatus {
    CdRetorno: string;
    DescRetorno: string;
    Ocorrencias: ReadonlyArray<DeREContentEvtRetornoMensalIdeStatusOcorrencias>;
}
export interface DeREContentEvtRetornoMensalInfoRecEv {
    NrRecibo?: string;
    SeqEvento?: string;
    ProtocoloLote?: string;
    DhRecepcao: string;
    DhProcess: string;
    TpEv: string;
    Hash: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoIdePeriodo {
    PerApur: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoAdic {
    NrReciboBalancete: string;
    NrReciboAplicFin?: string;
    NrReciboRelDedu: ReadonlyArray<string>;
    NrReciboOperTitPub?: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes {
    PRateioDespCapt?: string;
    PRevDedAtoCoop?: string;
    PExportIaV?: string;
    PExportVI?: string;
    PExportIX?: string;
    PExportXI?: string;
    PExportXIII?: string;
    PExportXIV?: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS {
    VBCIBS: string;
    VBCNIBS?: string;
    VDedBCN?: string;
    VBCApurIBS: string;
    PIBSMun: string;
    VIBSMun: string;
    PIBSUF: string;
    VIBSUF: string;
    PIBS: string;
    VIBSTot: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS {
    VBCCBS: string;
    VBCNCBS?: string;
    VDedBCN?: string;
    VBCApurCBS: string;
    PCBS: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN {
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS;
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC {
    CodBC: string;
    XDetBC: string;
    GCoeficientes?: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes;
    MemoriaCalculo: string;
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS;
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS;
    InfoBCN?: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos {
    VIBSMun: string;
    VIBSUF: string;
    VIBSTot: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro {
    DetBC: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC>;
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS {
    VBCIBS: string;
    VBCNIBS?: string;
    VDedBCN?: string;
    VBCApurIBS: string;
    PIBSMun: string;
    VIBSMun: string;
    PIBSUF: string;
    VIBSUF: string;
    PIBS: string;
    VIBSTot: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS {
    VBCCBS: string;
    VBCNCBS?: string;
    VDedBCN?: string;
    VBCApurCBS: string;
    PCBS: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN {
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS;
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC {
    CodBC: string;
    XDetBC: string;
    MemoriaCalculo: string;
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS;
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS;
    InfoBCN?: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos {
    VIBSMun: string;
    VIBSUF: string;
    VIBSTot: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotSaude {
    DetBC: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC>;
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes {
    PExportProg?: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS {
    VBCIBS: string;
    VBCNIBS?: string;
    VDedBCN?: string;
    VBCApurIBS: string;
    PIBSMun: string;
    VIBSMun: string;
    PIBSUF: string;
    VIBSUF: string;
    PIBS: string;
    VIBSTot: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS {
    VBCCBS: string;
    VBCNCBS?: string;
    VDedBCN?: string;
    VBCApurCBS: string;
    PCBS: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS {
    VBCIS: string;
    VBCApurIS: string;
    PIS: string;
    VIS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN {
    CodBCN: string;
    PerOrigem: string;
    VOrigemIni: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS {
    CodBCNRaiz: string;
    VSaldoAnt: string;
    VUtilPer: string;
    VSaldoFinal: string;
    QtdOrigens: string;
    DetBCN: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN>;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN {
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS;
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC {
    CodBC: string;
    XDetBC: string;
    GCoeficientes?: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes;
    MemoriaCalculo: string;
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS;
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS;
    GBCIS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS;
    InfoBCN?: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos {
    VIS: string;
    VIBSMun: string;
    VIBSUF: string;
    VIBSTot: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEventoInfoTotProg {
    DetBC: ReadonlyArray<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC>;
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos;
}
export interface DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral {
    VIS?: string;
    VIBSMun: string;
    VIBSUF: string;
    VIBSTot: string;
    VCBS: string;
}
export interface DeREContentEvtRetornoMensalInfoEvento {
    IdePeriodo: DeREContentEvtRetornoMensalInfoEventoIdePeriodo;
    InfoAdic: DeREContentEvtRetornoMensalInfoEventoInfoAdic;
    InfoTotFinanceiro?: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro;
    InfoTotSaude?: DeREContentEvtRetornoMensalInfoEventoInfoTotSaude;
    InfoTotProg?: DeREContentEvtRetornoMensalInfoEventoInfoTotProg;
    TotalTributosGeral: DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral;
}
export interface DeREContentEvtRetornoMensal {
    ID: string;
    IdeContrib: DeREContentEvtRetornoMensalIdeContrib;
    IdeStatus: DeREContentEvtRetornoMensalIdeStatus;
    InfoRecEv: DeREContentEvtRetornoMensalInfoRecEv;
    InfoEvento?: DeREContentEvtRetornoMensalInfoEvento;
}
export interface DeREContent {
    EvtRetornoMensal: DeREContentEvtRetornoMensal;
    Signature: SignatureType;
}
export interface DeRE {
    XMLName: string;
    Content: DeREContent;
}
export interface CanonicalizationMethod {
    XMLName: string;
    Content: CanonicalizationMethodType;
}
export interface DSAKeyValue {
    XMLName: string;
    Content: DSAKeyValueType;
}
export interface DigestMethod {
    XMLName: string;
    Content: DigestMethodType;
}
export interface DigestValue {
    XMLName: string;
    Value: DigestValueType;
}
export interface KeyInfo {
    XMLName: string;
    Content: KeyInfoType;
}
export interface KeyName {
    XMLName: string;
    Value: String;
}
export interface KeyValue {
    XMLName: string;
    Content: KeyValueType;
}
export interface Manifest {
    XMLName: string;
    Content: ManifestType;
}
export interface MgmtData {
    XMLName: string;
    Value: String;
}
export interface Object {
    XMLName: string;
    Content: ObjectType;
}
export interface PGPData {
    XMLName: string;
    Content: PGPDataType;
}
export interface RSAKeyValue {
    XMLName: string;
    Content: RSAKeyValueType;
}
export interface Reference {
    XMLName: string;
    Content: ReferenceType;
}
export interface RetrievalMethod {
    XMLName: string;
    Content: RetrievalMethodType;
}
export interface SPKIData {
    XMLName: string;
    Content: SPKIDataType;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export interface SignatureMethod {
    XMLName: string;
    Content: SignatureMethodType;
}
export interface SignatureProperties {
    XMLName: string;
    Content: SignaturePropertiesType;
}
export interface SignatureProperty {
    XMLName: string;
    Content: SignaturePropertyType;
}
export interface SignatureValue {
    XMLName: string;
    Content: SignatureValueType;
}
export interface SignedInfo {
    XMLName: string;
    Content: SignedInfoType;
}
export interface Transform {
    XMLName: string;
    Content: TransformType;
}
export interface Transforms {
    XMLName: string;
    Content: TransformsType;
}
export interface X509Data {
    XMLName: string;
    Content: X509DataType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtRetornoMensal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 evtRetornoMensal","DeREContentEvtRetornoMensal",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtRetornoMensal":[["ID","id,attr","string",false],["IdeContrib","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideContrib","DeREContentEvtRetornoMensalIdeContrib",false],["IdeStatus","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideStatus","DeREContentEvtRetornoMensalIdeStatus",false],["InfoRecEv","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoRecEv","DeREContentEvtRetornoMensalInfoRecEv",false],["InfoEvento","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoEvento,omitempty","DeREContentEvtRetornoMensalInfoEvento",false]],"DeREContentEvtRetornoMensalIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrInsc","string",false]],"DeREContentEvtRetornoMensalIdeStatus":[["CdRetorno","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 cdRetorno","string",false],["DescRetorno","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descRetorno","string",false],["Ocorrencias","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ocorrencias,omitempty","DeREContentEvtRetornoMensalIdeStatusOcorrencias",true]],"DeREContentEvtRetornoMensalIdeStatusOcorrencias":[["Codigo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codigo","string",false],["Descricao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descricao","string",false],["Tipo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tipo","string",false],["Localizacao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 localizacao,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEvento":[["IdePeriodo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 idePeriodo","DeREContentEvtRetornoMensalInfoEventoIdePeriodo",false],["InfoAdic","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoAdic","DeREContentEvtRetornoMensalInfoEventoInfoAdic",false],["InfoTotFinanceiro","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotFinanceiro,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro",false],["InfoTotSaude","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotSaude,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaude",false],["InfoTotProg","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotProg,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProg",false],["TotalTributosGeral","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributosGeral","DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral",false]],"DeREContentEvtRetornoMensalInfoEventoIdePeriodo":[["PerApur","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perApur","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoAdic":[["NrReciboBalancete","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboBalancete","string",false],["NrReciboAplicFin","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboAplicFin,omitempty","string",false],["NrReciboRelDedu","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboRelDedu,omitempty","string",true],["NrReciboOperTitPub","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboOperTitPub,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["GCoeficientes","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes":[["PRateioDespCapt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRateioDespCapt,omitempty","string",false],["PRevDedAtoCoop","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRevDedAtoCoop,omitempty","string",false],["PExportIaV","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIaV,omitempty","string",false],["PExportVI","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportVI,omitempty","string",false],["PExportIX","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIX,omitempty","string",false],["PExportXI","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXI,omitempty","string",false],["PExportXIII","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIII,omitempty","string",false],["PExportXIV","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIV,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos":[["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProg":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["GCoeficientes","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS",false],["GBCIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS":[["VBCIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIS","string",false],["VBCApurIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIS","string",false],["PIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIS","string",false],["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes":[["PExportProg","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportProg,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos":[["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaude":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos":[["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral":[["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS,omitempty","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoRecEv":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrRecibo,omitempty","string",false],["SeqEvento","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 seqEvento,omitempty","string",false],["ProtocoloLote","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 protocoloLote,omitempty","string",false],["DhRecepcao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhRecepcao","string",false],["DhProcess","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhProcess","string",false],["TpEv","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tpEv","string",false],["Hash","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 hash","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]};
