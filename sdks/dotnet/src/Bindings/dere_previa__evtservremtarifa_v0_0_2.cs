#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_dere_previa__evtservremtarifa_v0_0_2;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class CanonicalizationMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public readonly record struct CryptoBinary(string Value);
public sealed class DSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# P,omitempty")]
    public CryptoBinary? P { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Q,omitempty")]
    public CryptoBinary? Q { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# G,omitempty")]
    public CryptoBinary? G { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Y")]
    public required CryptoBinary Y { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# J,omitempty")]
    public CryptoBinary? J { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Seed,omitempty")]
    public CryptoBinary? Seed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty")]
    public CryptoBinary? PgenCounter { get; init; }
}
public sealed class DigestMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public readonly record struct DigestValueType(string Value);
public readonly record struct HMACOutputLengthType(string Value);
public sealed class KeyInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class KeyValueType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class ManifestType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference,omitempty")]
    public required ReferenceType[] Reference { get; init; }
}
public sealed class ObjectType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("MimeType,attr,omitempty")]
    public String? MimeType { get; init; }
    [FiscalTributarioBrasil.XmlField("Encoding,attr,omitempty")]
    public AnyURI? Encoding { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class PGPDataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class RSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Modulus")]
    public required CryptoBinary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Exponent")]
    public required CryptoBinary Exponent { get; init; }
}
public sealed class ReferenceType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("URI,attr,omitempty")]
    public AnyURI? URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms,omitempty")]
    public TransformsType? Transforms { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required DigestMethodType DigestMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required DigestValueType DigestValue { get; init; }
}
public sealed class RetrievalMethodType {
    [FiscalTributarioBrasil.XmlField("URI,attr,omitempty")]
    public AnyURI? URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms,omitempty")]
    public TransformsType? Transforms { get; init; }
}
public sealed class SPKIDataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignatureMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignaturePropertiesType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty")]
    public required SignaturePropertyType[] SignatureProperty { get; init; }
}
public sealed class SignaturePropertyType {
    [FiscalTributarioBrasil.XmlField("Target,attr")]
    public required AnyURI Target { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignatureType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required SignedInfoType SignedInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required SignatureValueType SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty")]
    public KeyInfoType? KeyInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Object,omitempty")]
    public required ObjectType[] Object { get; init; }
}
public sealed class SignatureValueType {
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required Base64Binary Value { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
}
public sealed class SignedInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required CanonicalizationMethodType CanonicalizationMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required SignatureMethodType SignatureMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference,omitempty")]
    public required ReferenceType[] Reference { get; init; }
}
public sealed class TransformType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TransformsType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform,omitempty")]
    public required TransformType[] Transform { get; init; }
}
public sealed class X509DataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class X509IssuerSerialType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509IssuerName")]
    public required String X509IssuerName { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509SerialNumber")]
    public required Integer X509SerialNumber { get; init; }
}
public readonly record struct ID(string Value);
public readonly record struct AnyURI(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct Integer(string Value);
public readonly record struct String(string Value);
public sealed class DeREContentEvtServRemTarifaIdeEvento {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 finEvt")]
    public required string FinEvt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 tpAmb")]
    public required string TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 aplicEmi")]
    public required string AplicEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 verAplic")]
    public required string VerAplic { get; init; }
}
public sealed class DeREContentEvtServRemTarifaIdeContrib {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 nrInsc")]
    public required string NrInsc { get; init; }
}
public sealed class DeREContentEvtServRemTarifaIdePeriodo {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 perApur")]
    public required string PerApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 subPer")]
    public required string SubPer { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperIdePartesInfoAdqAdqExterior {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 NIF,omitempty")]
    public string? NIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 cNaoNIF,omitempty")]
    public string? CNaoNIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 nrDocIdent,omitempty")]
    public string? NrDocIdent { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 cPais")]
    public required string CPais { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperIdePartesInfoAdq {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 CPF,omitempty")]
    public string? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 CNPJ,omitempty")]
    public string? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 cMun,omitempty")]
    public string? CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 adqExterior,omitempty")]
    public DeREContentEvtServRemTarifaInfoOperGOperIdePartesInfoAdqAdqExterior? AdqExterior { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperIdePartes {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 infoAdq")]
    public required DeREContentEvtServRemTarifaInfoOperGOperIdePartesInfoAdq InfoAdq { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperQualifOper {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 indPresenc,omitempty")]
    public string? IndPresenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 cMunOper,omitempty")]
    public string? CMunOper { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperGBC {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 vBCApur")]
    public required string VBCApur { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperGTributos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 vBCTrib")]
    public required string VBCTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 pIBSMunTrib")]
    public required string PIBSMunTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 vIBSMunTrib")]
    public required string VIBSMunTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 pIBSUFTrib")]
    public required string PIBSUFTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 vIBSUFTrib")]
    public required string VIBSUFTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 pCBSTrib")]
    public required string PCBSTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 vCBSTrib")]
    public required string VCBSTrib { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOper {
    [FiscalTributarioBrasil.XmlField("seq,attr")]
    public required string Seq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 seqRef,omitempty")]
    public string? SeqRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 dhOper")]
    public required string DhOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 qualifOper,omitempty")]
    public DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperQualifOper? QualifOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 gBC")]
    public required DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperGBC GBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 gTributos")]
    public required DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOperGTributos GTributos { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOperDadosOper {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 detOper,omitempty")]
    public required DeREContentEvtServRemTarifaInfoOperGOperDadosOperDetOper[] DetOper { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOperGOper {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 chAgrup")]
    public required string ChAgrup { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 codBC")]
    public required string CodBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 chAgrupRef,omitempty")]
    public string? ChAgrupRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 idePartes")]
    public required DeREContentEvtServRemTarifaInfoOperGOperIdePartes IdePartes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 dadosOper")]
    public required DeREContentEvtServRemTarifaInfoOperGOperDadosOper DadosOper { get; init; }
}
public sealed class DeREContentEvtServRemTarifaInfoOper {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 gOper")]
    public required DeREContentEvtServRemTarifaInfoOperGOper GOper { get; init; }
}
public sealed class DeREContentEvtServRemTarifa {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 ideEvento")]
    public required DeREContentEvtServRemTarifaIdeEvento IdeEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 ideContrib")]
    public required DeREContentEvtServRemTarifaIdeContrib IdeContrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 idePeriodo")]
    public required DeREContentEvtServRemTarifaIdePeriodo IdePeriodo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 infoOper")]
    public required DeREContentEvtServRemTarifaInfoOper InfoOper { get; init; }
}
public sealed class DeREContent {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 evtServRemTarifa")]
    public required DeREContentEvtServRemTarifa EvtServRemTarifa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class DeRE {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtServRemTarifa/v0_0_2 DeRE")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DeREContent Content { get; init; }
}
public sealed class CanonicalizationMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required CanonicalizationMethodType Content { get; init; }
}
public sealed class DSAKeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DSAKeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DSAKeyValueType Content { get; init; }
}
public sealed class DigestMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DigestMethodType Content { get; init; }
}
public sealed class DigestValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required DigestValueType Value { get; init; }
}
public sealed class KeyInfo {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required KeyInfoType Content { get; init; }
}
public sealed class KeyName {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyName")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required String Value { get; init; }
}
public sealed class KeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required KeyValueType Content { get; init; }
}
public sealed class Manifest {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Manifest")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ManifestType Content { get; init; }
}
public sealed class MgmtData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# MgmtData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required String Value { get; init; }
}
public sealed class Object {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Object")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ObjectType Content { get; init; }
}
public sealed class PGPData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# PGPData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required PGPDataType Content { get; init; }
}
public sealed class RSAKeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# RSAKeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required RSAKeyValueType Content { get; init; }
}
public sealed class Reference {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ReferenceType Content { get; init; }
}
public sealed class RetrievalMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# RetrievalMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required RetrievalMethodType Content { get; init; }
}
public sealed class SPKIData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SPKIData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SPKIDataType Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
public sealed class SignatureMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureMethodType Content { get; init; }
}
public sealed class SignatureProperties {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperties")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignaturePropertiesType Content { get; init; }
}
public sealed class SignatureProperty {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperty")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignaturePropertyType Content { get; init; }
}
public sealed class SignatureValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureValueType Content { get; init; }
}
public sealed class SignedInfo {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignedInfoType Content { get; init; }
}
public sealed class Transform {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TransformType Content { get; init; }
}
public sealed class Transforms {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TransformsType Content { get; init; }
}
public sealed class X509Data {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Data")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required X509DataType Content { get; init; }
}
