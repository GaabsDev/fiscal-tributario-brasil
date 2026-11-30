export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TCEventoVia {
    Versao: TSVerNFSeVia;
    InfEventoVia: TCInfEventoVia;
    Signature: SignatureType;
}
export interface TCEventoViaProc {
    Evento: TCEventoVia;
    ProtEventoVia: TCInfProtEventoVia;
}
export interface TCInfEventoVia {
    ID: TSIDEvento;
    TpAmb: TSTipoAmbiente;
    VerAplic: TSVersaoEmissor;
    DhEvento: TSDateTimeUTC;
    ChNFSeVia: TSChaveNFSeVia;
    NSeqEvento: TSNum3Dig;
    E101101?: TE101101;
    E105102?: TE105102;
    E203202?: TE203202;
    E203204?: TE203204;
}
export interface TCInfProtEventoVia {
    InfProt: TCProtEventoVia;
}
export interface TCProtEventoVia {
    TpAmb: TSTipoAmbiente;
    VerAplic: TSVersaoEmissor;
    ChNFSeVia: TSChaveNFSeVia;
    TpEventoVia: TSTipoEventoVia;
    NSeqEvento: TSNum3Dig;
    DhRecbto: TSDateTimeUTC;
    NProt: TSNumProtocolo;
}
export interface TE101101 {
    XDesc: string;
    CMotivo: TSCodJustCanc;
    XMotivo: TSMotivo;
}
export interface TE105102 {
    XDesc: string;
    CMotivo: TSCodJustSubst;
    XMotivo?: TSMotivo;
    ChSubstituta: TSChaveNFSeVia;
}
export interface TE203202 {
    XDesc: string;
    TpNi: string;
    CNPJCPF: string;
    XRazaoSocial: string;
}
export interface TE203204 {
    XDesc: string;
    TpNi: string;
    CNPJCPF: string;
    XRazaoSocial: string;
    CCodMotivoRejeicao: TSCodMotivoRejeicaoManif;
    XMotivoRejeita?: string;
}
export type TSAliqCOFINSDesc2V2 = string;
export type TSAliqDesc2V2 = string;
export type TSAliqEfetMunDesc2V2 = string;
export type TSAliqEfetUFDesc2V2 = string;
export type TSAliqPISDesc2V2 = string;
export type TSBCDesc15V2 = string;
export type TSBCIBSCBSDesc15V2 = string;
export type TSBCPISCOFINSDesc15V2 = string;
export type TSCNPJ = string;
export type TSCNPJFornec = string;
export type TSCPF = string;
export type TSCategoriaVeiculo = string;
export type TSChaveNFSeVia = string;
export type TSCodAcessoPedagio = string;
export type TSCodCST = string;
export type TSCodClassTrib = string;
export type TSCodContrato = string;
export type TSCodJustCanc = string;
export type TSCodJustSubst = string;
export type TSCodMotivoRejeicaoManif = string;
export type TSCodMunIBGE = string;
export type TSCodNaoNIF = string;
export type TSCodTribNac = string;
export type TSCOFINSDesc15V2 = string;
export type TSCompetenciaDateTimeUTC = string;
export type TSData = string;
export type TSDateTimeUTC = string;
export type TSDec15V2 = string;
export type TSDec2V2 = string;
export type TSDec3V2 = string;
export type TSDec7V3 = string;
export type TSDec7V6 = string;
export type TSDesc150 = string;
export type TSDesc2000 = string;
export type TSDesc600 = string;
export type TSDescCondDesc15V2 = string;
export type TSDescIncondDesc15V2 = string;
export type TSDescricaoMotivoSubstituicao = string;
export type TSEmissaoDateTimeUTC = string;
export type TSIBSTotDesc15V2 = string;
export type TSISSQNDesc15V2 = string;
export type TSIDEvento = string;
export type TSIDNFSeVia = string;
export type TSIndOperacao = string;
export type TSKmPracaEmi = string;
export type TSLiqIBSCBSDesc15V2 = string;
export type TSLocEmiCodMunIBGE = string;
export type TSLocEmiDesc150 = string;
export type TSLocOperCodMunIBGE = string;
export type TSLocOperDesc150 = string;
export type TSModPagamento = string;
export type TSModPassagem = string;
export type TSMotivo = string;
export type TSMotivoSubstituicao = string;
export type TSMunFornec = string;
export type TSNBS = string;
export type TSNIF = string;
export type TSNomeFornecDesc150 = string;
export type TSNum3Dig = string;
export type TSNumNFSeVia = string;
export type TSNumProcExigSuspensa = string;
export type TSNumProtocolo = string;
export type TSOpExigSuspensa = string;
export type TSPercCBSDesc2V2 = string;
export type TSPISDesc15V2 = string;
export type TSPlaca = string;
export type TSPracaEmiCodigo = string;
export type TSPracaEmiDesc150 = string;
export type TSRetCPDesc15V2 = string;
export type TSRetCSLLDesc15V2 = string;
export type TSRetIRRFDesc15V2 = string;
export type TSRodagem = string;
export type TSSentido = string;
export type TSSerie = string;
export type TSServDesc15V2 = string;
export type TSString = string;
export type TSStringComQuebraDeLinha = string;
export type TSTipoAmbiente = string;
export type TSTipoCST = string;
export type TSTipoEventoVia = string;
export type TSTipoRetPISCOFINS = string;
export type TSTotNFIBSCBSDesc15V2 = string;
export type TSTribISSQN = string;
export type TSValorCBSDesc15V2 = string;
export type TSValorIBSMunDesc15V2 = string;
export type TSValorIBSUFDesc15V2 = string;
export type TSVerNFSeVia = string;
export type TSVersaoEmissor = string;
export type TStat = string;
export type DigestValueType = string;
export interface KeyInfoType {
    ID?: ID;
    X509Data: X509DataType;
}
export interface ReferenceTypeDigestMethod {
    Algorithm: AnyURI;
}
export interface ReferenceType {
    ID?: ID;
    URI: string;
    TypeField?: AnyURI;
    Transforms: TransformsType;
    DigestMethod: ReferenceTypeDigestMethod;
    DigestValue: DigestValueType;
}
export interface SignatureType {
    ID?: ID;
    SignedInfo: SignedInfoType;
    SignatureValue: SignatureValueType;
    KeyInfo: KeyInfoType;
}
export interface SignatureValueType {
    Value: Base64Binary;
    ID?: ID;
}
export interface SignedInfoTypeCanonicalizationMethod {
    Algorithm: AnyURI;
}
export interface SignedInfoTypeSignatureMethod {
    Algorithm: AnyURI;
}
export interface SignedInfoType {
    ID?: ID;
    CanonicalizationMethod: SignedInfoTypeCanonicalizationMethod;
    SignatureMethod: SignedInfoTypeSignatureMethod;
    Reference: ReferenceType;
}
export type TTransformURI = string;
export interface TransformType {
    Algorithm: TTransformURI;
    XPath: ReadonlyArray<String>;
}
export interface TransformsType {
    Transform: ReadonlyArray<TransformType>;
}
export interface X509DataType {
    X509Certificate: Base64Binary;
}
export type ID = string;
export type AnyURI = string;
export type Base64Binary = string;
export type String = string;
export interface EventoViaProc {
    XMLName: string;
    Content: TCEventoViaProc;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EventoViaProc":[["XMLName","http://www.sped.fazenda.gov.br/nfsevia eventoViaProc","string",false],["Content","","TCEventoViaProc",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCEventoVia":[["Versao","versao,attr","TSVerNFSeVia",false],["InfEventoVia","http://www.sped.fazenda.gov.br/nfsevia infEventoVia","TCInfEventoVia",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCEventoViaProc":[["Evento","http://www.sped.fazenda.gov.br/nfsevia evento","TCEventoVia",false],["ProtEventoVia","http://www.sped.fazenda.gov.br/nfsevia protEventoVia","TCInfProtEventoVia",false]],"TCInfEventoVia":[["ID","id,attr","TSIDEvento",false],["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["DhEvento","http://www.sped.fazenda.gov.br/nfsevia dhEvento","TSDateTimeUTC",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfsevia nSeqEvento","TSNum3Dig",false],["E101101","http://www.sped.fazenda.gov.br/nfsevia e101101,omitempty","TE101101",false],["E105102","http://www.sped.fazenda.gov.br/nfsevia e105102,omitempty","TE105102",false],["E203202","http://www.sped.fazenda.gov.br/nfsevia e203202,omitempty","TE203202",false],["E203204","http://www.sped.fazenda.gov.br/nfsevia e203204,omitempty","TE203204",false]],"TCInfProtEventoVia":[["InfProt","http://www.sped.fazenda.gov.br/nfsevia infProt","TCProtEventoVia",false]],"TCProtEventoVia":[["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["TpEventoVia","http://www.sped.fazenda.gov.br/nfsevia tpEventoVia","TSTipoEventoVia",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfsevia nSeqEvento","TSNum3Dig",false],["DhRecbto","http://www.sped.fazenda.gov.br/nfsevia dhRecbto","TSDateTimeUTC",false],["NProt","http://www.sped.fazenda.gov.br/nfsevia nProt","TSNumProtocolo",false]],"TE101101":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSCodJustCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo","TSMotivo",false]],"TE105102":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty","TSMotivo",false],["ChSubstituta","http://www.sped.fazenda.gov.br/nfsevia chSubstituta","TSChaveNFSeVia",false]],"TE203202":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["TpNi","http://www.sped.fazenda.gov.br/nfsevia tpNi","string",false],["CNPJCPF","http://www.sped.fazenda.gov.br/nfsevia CNPJCPF","string",false],["XRazaoSocial","http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial","string",false]],"TE203204":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["TpNi","http://www.sped.fazenda.gov.br/nfsevia tpNi","string",false],["CNPJCPF","http://www.sped.fazenda.gov.br/nfsevia CNPJCPF","string",false],["XRazaoSocial","http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial","string",false],["CCodMotivoRejeicao","http://www.sped.fazenda.gov.br/nfsevia cCodMotivoRejeicao","TSCodMotivoRejeicaoManif",false],["XMotivoRejeita","http://www.sped.fazenda.gov.br/nfsevia xMotivoRejeita,omitempty","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
