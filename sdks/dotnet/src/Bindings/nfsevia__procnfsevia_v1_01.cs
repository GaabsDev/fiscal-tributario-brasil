#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfsevia__procnfsevia_v1_01;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TCCBS {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliq")]
    public required TSPercCBSDesc2V2 PAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vCBS")]
    public required TSValorCBSDesc15V2 VCBS { get; init; }
}
public sealed class TCDescCondIncond {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vDescIncond,omitempty")]
    public TSDescIncondDesc15V2? VDescIncond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vDescCond,omitempty")]
    public TSDescCondDesc15V2? VDescCond { get; init; }
}
public sealed class TCExigSusp {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpSusp")]
    public required TSOpExigSuspensa TpSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nProcesso")]
    public required TSNumProcExigSuspensa NProcesso { get; init; }
}
public sealed class TCExplVia {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia categVeic")]
    public required TSCategoriaVeiculo CategVeic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia sentido")]
    public required TSSentido Sentido { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia placa")]
    public required TSPlaca Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia codAcessoPed")]
    public required TSCodAcessoPedagio CodAcessoPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia modPassagem")]
    public required TSModPassagem ModPassagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia codContrato")]
    public required TSCodContrato CodContrato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xInfComp,omitempty")]
    public TSDesc2000? XInfComp { get; init; }
}
public sealed class TCFornec {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia CNPJ")]
    public required TSCNPJFornec CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xNome,omitempty")]
    public TSNomeFornecDesc150? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cMun")]
    public required TSMunFornec CMun { get; init; }
}
public sealed class TCGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vIBSTot")]
    public required TSIBSTotDesc15V2 VIBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia uf")]
    public required TCIBSUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia mun")]
    public required TCIBSMun Mun { get; init; }
}
public sealed class TCIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia CST")]
    public required TSCodCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cClassTrib")]
    public required TSCodClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cIndOp")]
    public required TSIndOperacao CIndOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vBC")]
    public required TSBCIBSCBSDesc15V2 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vLiq")]
    public required TSLiqIBSCBSDesc15V2 VLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vTotNF")]
    public required TSTotNFIBSCBSDesc15V2 VTotNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia gIBS")]
    public required TCGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia gCBS")]
    public required TCCBS GCBS { get; init; }
}
public sealed class TCIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliqEfetMun")]
    public required TSAliqEfetMunDesc2V2 PAliqEfetMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vIBSMun")]
    public required TSValorIBSMunDesc15V2 VIBSMun { get; init; }
}
public sealed class TCIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliqEfetUF")]
    public required TSAliqEfetUFDesc2V2 PAliqEfetUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vIBSUF")]
    public required TSValorIBSUFDesc15V2 VIBSUF { get; init; }
}
public sealed class TCISSQN {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vBC")]
    public required TSBCDesc15V2 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliq")]
    public required TSAliqDesc2V2 PAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vISSQN")]
    public required TSISSQNDesc15V2 VISSQN { get; init; }
}
public sealed class TCInfNFSeVia {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required TSIDNFSeVia ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia verAplic")]
    public required TSVersaoEmissor VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia dhEmi")]
    public required TSEmissaoDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia dhCompet")]
    public required TSCompetenciaDateTimeUTC DhCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia subst,omitempty")]
    public TCSubst? Subst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia fornec")]
    public required TCFornec Fornec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia serv")]
    public required TCServ Serv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia valores")]
    public required TCValores Valores { get; init; }
}
public sealed class TCInfProtNFSeVia {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia infProt")]
    public required TCProtNFSeVia InfProt { get; init; }
}
public sealed class TCNFSeVia {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TSVerNFSeVia Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia infNFSeVia")]
    public required TCInfNFSeVia InfNFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCNFSeViaProc {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia NFSeVia")]
    public required TCNFSeVia NFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia protNFSeVia")]
    public required TCInfProtNFSeVia ProtNFSeVia { get; init; }
}
public sealed class TCPiscofins {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia CST")]
    public required TSTipoCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vBCPisCofins,omitempty")]
    public TSBCPISCOFINSDesc15V2? VBCPISCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliqPis,omitempty")]
    public TSAliqPISDesc2V2? PAliqPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia pAliqCofins,omitempty")]
    public TSAliqCOFINSDesc2V2? PAliqCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vPis,omitempty")]
    public TSPISDesc15V2? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vCofins,omitempty")]
    public TSCOFINSDesc15V2? VCOFINS { get; init; }
}
public sealed class TCProtNFSeVia {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia verAplic")]
    public required TSVersaoEmissor VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia chNFSeVia")]
    public required TSChaveNFSeVia ChNFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia dhRecbto")]
    public required TSDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nProt")]
    public required TSNumProtocolo NProt { get; init; }
}
public sealed class TCServ {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cLocOper")]
    public required TSLocOperCodMunIBGE CLocOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xLocOper")]
    public required TSLocOperDesc150 XLocOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cPracaEmi")]
    public required TSPracaEmiCodigo CPracaEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xPracaEmi")]
    public required TSPracaEmiDesc150 XPracaEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia kmPracaEmi")]
    public required TSKmPracaEmi KmPracaEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cLocEmi")]
    public required TSLocEmiCodMunIBGE CLocEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xLocEmi")]
    public required TSLocEmiDesc150 XLocEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nNFSeVia")]
    public required TSNumNFSeVia NNFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia serie")]
    public required TSSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cTribNac")]
    public required TSCodTribNac CTribNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cNBS")]
    public required TSNBS CNBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia explVia")]
    public required TCExplVia ExplVia { get; init; }
}
public sealed class TCSubst {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia chSubstda")]
    public required TSChaveNFSeVia ChSubstda { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cMotivo")]
    public required TSMotivoSubstituicao CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty")]
    public TSDescricaoMotivoSubstituicao? XMotivo { get; init; }
}
public sealed class TCTrib {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia issqn")]
    public required TCISSQN ISSQN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tribFed,omitempty")]
    public TCTribFed? TribFed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia ibscbs,omitempty")]
    public TCIBSCBS? Ibscbs { get; init; }
}
public sealed class TCTribFed {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia piscofins,omitempty")]
    public TCPiscofins? Piscofins { get; init; }
}
public sealed class TCValores {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vServ")]
    public required TSServDesc15V2 VServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia modPagamento")]
    public required TSModPagamento ModPagamento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia vDescCondIncond,omitempty")]
    public TCDescCondIncond? VDescCondIncond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia trib")]
    public required TCTrib Trib { get; init; }
}
public readonly record struct TSAliqCOFINSDesc2V2(string Value);
public readonly record struct TSAliqDesc2V2(string Value);
public readonly record struct TSAliqEfetMunDesc2V2(string Value);
public readonly record struct TSAliqEfetUFDesc2V2(string Value);
public readonly record struct TSAliqPISDesc2V2(string Value);
public readonly record struct TSBCDesc15V2(string Value);
public readonly record struct TSBCIBSCBSDesc15V2(string Value);
public readonly record struct TSBCPISCOFINSDesc15V2(string Value);
public readonly record struct TSCNPJ(string Value);
public readonly record struct TSCNPJFornec(string Value);
public readonly record struct TSCPF(string Value);
public readonly record struct TSCategoriaVeiculo(string Value);
public readonly record struct TSChaveNFSeVia(string Value);
public readonly record struct TSCodAcessoPedagio(string Value);
public readonly record struct TSCodCST(string Value);
public readonly record struct TSCodClassTrib(string Value);
public readonly record struct TSCodContrato(string Value);
public readonly record struct TSCodJustCanc(string Value);
public readonly record struct TSCodJustSubst(string Value);
public readonly record struct TSCodMotivoRejeicaoManif(string Value);
public readonly record struct TSCodMunIBGE(string Value);
public readonly record struct TSCodNaoNIF(string Value);
public readonly record struct TSCodTribNac(string Value);
public readonly record struct TSCOFINSDesc15V2(string Value);
public readonly record struct TSCompetenciaDateTimeUTC(string Value);
public readonly record struct TSData(string Value);
public readonly record struct TSDateTimeUTC(string Value);
public readonly record struct TSDec15V2(string Value);
public readonly record struct TSDec2V2(string Value);
public readonly record struct TSDec3V2(string Value);
public readonly record struct TSDec7V3(string Value);
public readonly record struct TSDec7V6(string Value);
public readonly record struct TSDesc150(string Value);
public readonly record struct TSDesc2000(string Value);
public readonly record struct TSDesc600(string Value);
public readonly record struct TSDescCondDesc15V2(string Value);
public readonly record struct TSDescIncondDesc15V2(string Value);
public readonly record struct TSDescricaoMotivoSubstituicao(string Value);
public readonly record struct TSEmissaoDateTimeUTC(string Value);
public readonly record struct TSIBSTotDesc15V2(string Value);
public readonly record struct TSISSQNDesc15V2(string Value);
public readonly record struct TSIDEvento(string Value);
public readonly record struct TSIDNFSeVia(string Value);
public readonly record struct TSIndOperacao(string Value);
public readonly record struct TSKmPracaEmi(string Value);
public readonly record struct TSLiqIBSCBSDesc15V2(string Value);
public readonly record struct TSLocEmiCodMunIBGE(string Value);
public readonly record struct TSLocEmiDesc150(string Value);
public readonly record struct TSLocOperCodMunIBGE(string Value);
public readonly record struct TSLocOperDesc150(string Value);
public readonly record struct TSModPagamento(string Value);
public readonly record struct TSModPassagem(string Value);
public readonly record struct TSMotivo(string Value);
public readonly record struct TSMotivoSubstituicao(string Value);
public readonly record struct TSMunFornec(string Value);
public readonly record struct TSNBS(string Value);
public readonly record struct TSNIF(string Value);
public readonly record struct TSNomeFornecDesc150(string Value);
public readonly record struct TSNum3Dig(string Value);
public readonly record struct TSNumNFSeVia(string Value);
public readonly record struct TSNumProcExigSuspensa(string Value);
public readonly record struct TSNumProtocolo(string Value);
public readonly record struct TSOpExigSuspensa(string Value);
public readonly record struct TSPercCBSDesc2V2(string Value);
public readonly record struct TSPISDesc15V2(string Value);
public readonly record struct TSPlaca(string Value);
public readonly record struct TSPracaEmiCodigo(string Value);
public readonly record struct TSPracaEmiDesc150(string Value);
public readonly record struct TSRetCPDesc15V2(string Value);
public readonly record struct TSRetCSLLDesc15V2(string Value);
public readonly record struct TSRetIRRFDesc15V2(string Value);
public readonly record struct TSRodagem(string Value);
public readonly record struct TSSentido(string Value);
public readonly record struct TSSerie(string Value);
public readonly record struct TSServDesc15V2(string Value);
public readonly record struct TSString(string Value);
public readonly record struct TSStringComQuebraDeLinha(string Value);
public readonly record struct TSTipoAmbiente(string Value);
public readonly record struct TSTipoCST(string Value);
public readonly record struct TSTipoRetPISCOFINS(string Value);
public readonly record struct TSTotNFIBSCBSDesc15V2(string Value);
public readonly record struct TSTribISSQN(string Value);
public readonly record struct TSValorCBSDesc15V2(string Value);
public readonly record struct TSValorIBSMunDesc15V2(string Value);
public readonly record struct TSValorIBSUFDesc15V2(string Value);
public readonly record struct TSVerNFSeVia(string Value);
public readonly record struct TSVersaoEmissor(string Value);
public readonly record struct TStat(string Value);
public readonly record struct DigestValueType(string Value);
public sealed class KeyInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Data")]
    public required X509DataType X509Data { get; init; }
}
public sealed class ReferenceTypeDigestMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class ReferenceType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("URI,attr")]
    public required string URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms")]
    public required TransformsType Transforms { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required ReferenceTypeDigestMethod DigestMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required DigestValueType DigestValue { get; init; }
}
public sealed class SignatureType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required SignedInfoType SignedInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required SignatureValueType SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo")]
    public required KeyInfoType KeyInfo { get; init; }
}
public sealed class SignatureValueType {
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required Base64Binary Value { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
}
public sealed class SignedInfoTypeCanonicalizationMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class SignedInfoTypeSignatureMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class SignedInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required SignedInfoTypeCanonicalizationMethod CanonicalizationMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required SignedInfoTypeSignatureMethod SignatureMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference")]
    public required ReferenceType Reference { get; init; }
}
public readonly record struct TTransformURI(string Value);
public sealed class TransformType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required TTransformURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# XPath,omitempty")]
    public required String[] XPath { get; init; }
}
public sealed class TransformsType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform,omitempty")]
    public required TransformType[] Transform { get; init; }
}
public sealed class X509DataType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Certificate")]
    public required Base64Binary X509Certificate { get; init; }
}
public readonly record struct ID(string Value);
public readonly record struct AnyURI(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct String(string Value);
public sealed class NFSeViaProc {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nfseViaProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TCNFSeViaProc Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
