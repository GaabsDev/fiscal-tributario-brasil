#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfsevia__proceventovia_v1_01;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TCEventoVia {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TSVerNFSeVia Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia infEventoVia")]
    public required TCInfEventoVia InfEventoVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCEventoViaProc {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia evento")]
    public required TCEventoVia Evento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia protEventoVia")]
    public required TCInfProtEventoVia ProtEventoVia { get; init; }
}
public sealed class TCInfEventoVia {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required TSIDEvento ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia verAplic")]
    public required TSVersaoEmissor VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia dhEvento")]
    public required TSDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia chNFSeVia")]
    public required TSChaveNFSeVia ChNFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nSeqEvento")]
    public required TSNum3Dig NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia e101101,omitempty")]
    public TE101101? E101101 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia e105102,omitempty")]
    public TE105102? E105102 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia e203202,omitempty")]
    public TE203202? E203202 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia e203204,omitempty")]
    public TE203204? E203204 { get; init; }
}
public sealed class TCInfProtEventoVia {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia infProt")]
    public required TCProtEventoVia InfProt { get; init; }
}
public sealed class TCProtEventoVia {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia verAplic")]
    public required TSVersaoEmissor VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia chNFSeVia")]
    public required TSChaveNFSeVia ChNFSeVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpEventoVia")]
    public required TSTipoEventoVia TpEventoVia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nSeqEvento")]
    public required TSNum3Dig NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia dhRecbto")]
    public required TSDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia nProt")]
    public required TSNumProtocolo NProt { get; init; }
}
public sealed class TE101101 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cMotivo")]
    public required TSCodJustCanc CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TE105102 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cMotivo")]
    public required TSCodJustSubst CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty")]
    public TSMotivo? XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia chSubstituta")]
    public required TSChaveNFSeVia ChSubstituta { get; init; }
}
public sealed class TE203202 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpNi")]
    public required string TpNi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia CNPJCPF")]
    public required string CNPJCPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial")]
    public required string XRazaoSocial { get; init; }
}
public sealed class TE203204 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia tpNi")]
    public required string TpNi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia CNPJCPF")]
    public required string CNPJCPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial")]
    public required string XRazaoSocial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia cCodMotivoRejeicao")]
    public required TSCodMotivoRejeicaoManif CCodMotivoRejeicao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia xMotivoRejeita,omitempty")]
    public string? XMotivoRejeita { get; init; }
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
public readonly record struct TSTipoEventoVia(string Value);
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
public sealed class EventoViaProc {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfsevia eventoViaProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TCEventoViaProc Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
