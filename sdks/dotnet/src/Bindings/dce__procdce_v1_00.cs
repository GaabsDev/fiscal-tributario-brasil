#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_dce__procdce_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCRT(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJVar(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCompet(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TDCeInfDCeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cDC")]
    public required string CDC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce mod")]
    public required TModDCe Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nDC")]
    public required TNF NDC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce tpEmis")]
    public required TtpEmis TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce tpEmit")]
    public required string TpEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nSiteAutoriz")]
    public required string NSiteAutoriz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce verProc")]
    public required string VerProc { get; init; }
}
public sealed class TDCeInfDCeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce idOutros,omitempty")]
    public string? IDOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
}
public sealed class TDCeInfDCeFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xOrgao")]
    public required string XOrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce UF")]
    public required TUF UF { get; init; }
}
public sealed class TDCeInfDCeMarketplace {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce Site")]
    public required string Site { get; init; }
}
public sealed class TDCeInfDCeTransportadora {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xNome")]
    public required string XNome { get; init; }
}
public sealed class TDCeInfDCeECT {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xNome")]
    public required string XNome { get; init; }
}
public sealed class TDCeInfDCeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce idOutros,omitempty")]
    public string? IDOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce enderDest")]
    public required TEndeDest EnderDest { get; init; }
}
public sealed class TDCeInfDCeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TDCeInfDCeDetProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce NCM")]
    public required string NCM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce qCom")]
    public required TDec1104Opc QCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce vUnCom")]
    public required string VUnCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce vProd")]
    public required string VProd { get; init; }
}
public sealed class TDCeInfDCeDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce prod")]
    public required TDCeInfDCeDetProd Prod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infAdProd,omitempty")]
    public string? InfAdProd { get; init; }
}
public sealed class TDCeInfDCeTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce vDC")]
    public required TDec1302 VDC { get; init; }
}
public sealed class TDCeInfDCeTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce modTrans")]
    public required string ModTrans { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CNPJTransp")]
    public required TCNPJOpc CNPJTransp { get; init; }
}
public sealed class TDCeInfDCeInfAdicObsEmit {
    [FiscalTributarioBrasil.XmlField("xCampo,attr,omitempty")]
    public string? XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TDCeInfDCeInfAdicObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr,omitempty")]
    public string? XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TDCeInfDCeInfAdicObsMarketplace {
    [FiscalTributarioBrasil.XmlField("xCampo,attr,omitempty")]
    public string? XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TDCeInfDCeInfAdicObsECT {
    [FiscalTributarioBrasil.XmlField("xCampo,attr,omitempty")]
    public string? XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TDCeInfDCeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infCpl,omitempty")]
    public string? InfCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infAdMarketplace,omitempty")]
    public string? InfAdMarketplace { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infAdECT,omitempty")]
    public string? InfAdECT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce obsEmit,omitempty")]
    public required TDCeInfDCeInfAdicObsEmit[] ObsEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce obsFisco,omitempty")]
    public required TDCeInfDCeInfAdicObsFisco[] ObsFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce obsMarketplace,omitempty")]
    public required TDCeInfDCeInfAdicObsMarketplace[] ObsMarketplace { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce obsECT,omitempty")]
    public required TDCeInfDCeInfAdicObsECT[] ObsECT { get; init; }
}
public sealed class TDCeInfDCeInfDec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xObs1")]
    public required string XObs1 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xObs2")]
    public required string XObs2 { get; init; }
}
public sealed class TDCeInfDCe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerDCe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce ide")]
    public required TDCeInfDCeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce emit")]
    public required TDCeInfDCeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce Fisco,omitempty")]
    public TDCeInfDCeFisco? Fisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce Marketplace,omitempty")]
    public TDCeInfDCeMarketplace? Marketplace { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce Transportadora,omitempty")]
    public TDCeInfDCeTransportadora? Transportadora { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce ECT,omitempty")]
    public TDCeInfDCeECT? ECT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce dest")]
    public required TDCeInfDCeDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce autXML,omitempty")]
    public required TDCeInfDCeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce det,omitempty")]
    public required TDCeInfDCeDet[] Det { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce total")]
    public required TDCeInfDCeTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce transp")]
    public required TDCeInfDCeTransp Transp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infAdic,omitempty")]
    public TDCeInfDCeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infDec")]
    public required TDCeInfDCeInfDec InfDec { get; init; }
}
public sealed class TDCeInfSolicDCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TDCeInfDCeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce qrCodDCe")]
    public required string QRCodDCe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce urlChave")]
    public required string URLChave { get; init; }
}
public sealed class TDCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infDCe")]
    public required TDCeInfDCe InfDCe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infSolicDCe")]
    public required TDCeInfSolicDCe InfSolicDCe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infDCeSupl")]
    public required TDCeInfDCeSupl InfDCeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec0302a04(string Value);
public readonly record struct TDec0302a04Max100(string Value);
public readonly record struct TDec0302a04Opc(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0303Opc(string Value);
public readonly record struct TDec04020408(string Value);
public readonly record struct TDec0503(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec0908(string Value);
public readonly record struct TDec0908Opc(string Value);
public readonly record struct TDec11001104(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public readonly record struct TDec13021304(string Value);
public readonly record struct TDec13021306(string Value);
public readonly record struct TDec13021308(string Value);
public readonly record struct TDoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEndeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cPais")]
    public required string CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xPais")]
    public required string XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cPais")]
    public required string CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xPais")]
    public required string XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce fone,omitempty")]
    public string? Fone { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce email,omitempty")]
    public TEmail? Email { get; init; }
}
public readonly record struct TFinDCe(string Value);
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImp {
}
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModDCe(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtDCeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce chDCe")]
    public required TChDFe ChDCe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtDCeInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtDCe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerDCe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infProt")]
    public required TProtDCeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce infFisco,omitempty")]
    public TProtDCeInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRetDCe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerDCe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce protDCe,omitempty")]
    public TProtDCe? ProtDCe { get; init; }
}
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTime(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TUtilizacao(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerDCe(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TtpEmis(string Value);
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
public sealed class DCeProcContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerDCe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce DCe")]
    public required TDCe DCe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce protDCe")]
    public required TProtDCe ProtDCe { get; init; }
}
public sealed class DCeProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/dce dceProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DCeProcContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
