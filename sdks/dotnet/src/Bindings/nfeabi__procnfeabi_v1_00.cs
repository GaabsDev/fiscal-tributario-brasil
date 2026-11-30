#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfeabi__procnfeabi_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class GTorna {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTorna")]
    public required TDec1302 VTorna { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi imovelTorna,omitempty")]
    public required TImovel[] ImovelTorna { get; init; }
}
public sealed class TAdquirente {
    [FiscalTributarioBrasil.XmlField("nAdquir,attr")]
    public required string NAdquir { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty")]
    public string? IndDeclarante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi enderAdquirente")]
    public required TEndereco EnderAdquirente { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pAquisicao,omitempty")]
    public TDec0304? PAquisicao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty")]
    public string? IndContrib { get; init; }
}
public readonly record struct TAmb(string Value);
public sealed class TAutXML {
    [FiscalTributarioBrasil.XmlField("nAutXML,attr")]
    public required String NAutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public sealed class TCadastroImovel {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cCIB,omitempty")]
    public string? CCIB { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indIPTU,omitempty")]
    public string? IndIPTU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nIPTU,omitempty")]
    public string? NIPTU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indINCRA,omitempty")]
    public string? IndINCRA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nINCRA,omitempty")]
    public string? NINCRA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indRIP,omitempty")]
    public string? IndRIP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nRIP,omitempty")]
    public string? NRIP { get; init; }
}
public readonly record struct TChDFe(string Value);
public readonly record struct TChNFeABI(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJVar(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public readonly record struct TData(string Value);
public readonly record struct TDate(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec030204(string Value);
public readonly record struct TDec0302a04(string Value);
public readonly record struct TDec0302a04Max100(string Value);
public readonly record struct TDec0302a04Opc(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0303Opc(string Value);
public readonly record struct TDec0304(string Value);
public readonly record struct TDec04020408(string Value);
public readonly record struct TDec0503(string Value);
public readonly record struct TDec0702(string Value);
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
public sealed class TDetPagImovel {
    [FiscalTributarioBrasil.XmlField("nDetPag,attr")]
    public required string NDetPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tPag")]
    public required string TPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xPag,omitempty")]
    public string? XPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vPag")]
    public required TDec1302 VPag { get; init; }
}
public sealed class TDetPagIncorpLote {
    [FiscalTributarioBrasil.XmlField("nDetPag,attr")]
    public required String NDetPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tParcela")]
    public required string TParcela { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nParcela")]
    public required string NParcela { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xParcela,omitempty")]
    public string? XParcela { get; init; }
}
public readonly record struct TEmail(string Value);
public sealed class TEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi enderEmit")]
    public required TEndereco EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpEmit")]
    public required string TpEmit { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty")]
    public string? XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cMun")]
    public required string CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi UF")]
    public required string UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi fone,omitempty")]
    public string? Fone { get; init; }
}
public sealed class TGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pCBS")]
    public required TDec0304 PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gRed")]
    public required TGRed GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vCBS")]
    public required TDec1302 VCBS { get; init; }
}
public sealed class TGCBSTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pCBS")]
    public required TDec0304 PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vCBS")]
    public required TDec1302 VCBS { get; init; }
}
public sealed class TGCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpEnteGov")]
    public required string TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pRedutor")]
    public required TDec030204 PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpOperGov")]
    public required string TpOperGov { get; init; }
}
public sealed class TGCont {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dhCont")]
    public required TDateTimeUTC DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xJust")]
    public required string XJust { get; init; }
}
public sealed class TGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSEstCred")]
    public required TDec1302 VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vCBSEstCred")]
    public required TDec1302 VCBSEstCred { get; init; }
}
public sealed class TGExigSusp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpSusp")]
    public required string TpSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nProcesso")]
    public required string NProcesso { get; init; }
}
public sealed class TGIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty")]
    public TGInfPagAntecip? GInfPagAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty")]
    public TDec1302? VOperacIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty")]
    public TDec1302? VTornaIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty")]
    public TDec1302? VRedAjusteIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty")]
    public TDec1302? VRedSocialIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSUF")]
    public required TGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSMun")]
    public required TGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gCBS")]
    public required TGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty")]
    public TGTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TGIBSCBSTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJIncImob")]
    public required TCNPJ CNPJIncImob { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty")]
    public TDate? DtRecUni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRecRecebRET")]
    public required TDec1302 VRecRecebRET { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRecFinRET")]
    public required TDec1302 VRecFinRET { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRecTotal")]
    public required TDec1302 VRecTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSUF")]
    public required TGIBSUFTransic GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSMun")]
    public required TGIBSMunTransic GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gCBS")]
    public required TGCBSTransic GCBS { get; init; }
}
public sealed class TGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pIBSMun")]
    public required TDec0304 PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gRed")]
    public required TGRed GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSMun")]
    public required TDec1302 VIBSMun { get; init; }
}
public sealed class TGIBSMunTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pIBSMun")]
    public required TDec0304 PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSMun")]
    public required TDec1302 VIBSMun { get; init; }
}
public sealed class TGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pIBSUF")]
    public required TDec0304 PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gRed")]
    public required TGRed GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSUF")]
    public required TDec1302 VIBSUF { get; init; }
}
public sealed class TGIBSUFTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pIBSUF")]
    public required TDec0304 PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSUF")]
    public required TDec1302 VIBSUF { get; init; }
}
public sealed class TGIncorpLote {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indIncorpLote")]
    public required string IndIncorpLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty")]
    public TCNPJ? CNPJempImob { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cCIBObra,omitempty")]
    public string? CCIBObra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNO,omitempty")]
    public string? CNO { get; init; }
}
public sealed class TGInfPagAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vPagAntecip")]
    public required TDec1302 VPagAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dtPagAntecip")]
    public required TDate DtPagAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indCNPJempImob")]
    public required string IndCNPJempImob { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty")]
    public TCNPJ? CNPJempImob { get; init; }
}
public sealed class TGInfTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gCompraGov,omitempty")]
    public TGCompraGov? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi IBSCBS")]
    public required TIBSCBS IBSCBS { get; init; }
}
public sealed class TGInfTribTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi IBSCBS")]
    public required TIBSCBSTransic IBSCBS { get; init; }
}
public sealed class TGIntermedCorret {
    [FiscalTributarioBrasil.XmlField("nCorretagem,attr")]
    public required string NCorretagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vCorretagem")]
    public required TDec1302 VCorretagem { get; init; }
}
public sealed class TGModNat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi modOper")]
    public required string ModOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi natOper")]
    public required string NatOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi detOper,omitempty")]
    public string? DetOper { get; init; }
}
public sealed class TGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi chNFePagAnt,omitempty")]
    public required TChNFeABI[] ChNFePagAnt { get; init; }
}
public sealed class TGRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pRedAliq")]
    public required TDec0304 PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pAliqEfet")]
    public required TDec0304 PAliqEfet { get; init; }
}
public sealed class TGRedAjusteImovel {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vInicial,omitempty")]
    public TDec1302? VInicial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vITBI,omitempty")]
    public TDec1302? VITBI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vLaudemio,omitempty")]
    public TDec1302? VLaudemio { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vContrap,omitempty")]
    public TDec1302? VContrap { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedAjusteImovel")]
    public required TDec1302 VRedAjusteImovel { get; init; }
}
public sealed class TGTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF")]
    public required TDec0304 PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTribIBSUF")]
    public required TDec1302 VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun")]
    public required TDec0304 PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTribIBSMun")]
    public required TDec1302 VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pAliqCBS")]
    public required TDec0304 PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTribCBS")]
    public required TDec1302 VTribCBS { get; init; }
}
public sealed class TIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cClassTrib")]
    public required string CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty")]
    public TGIBSCBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty")]
    public TGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTransic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cClassTrib")]
    public required string CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty")]
    public TGExigSusp? GExigSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic")]
    public required TGIBSCBSTransic GIBSCBSTransic { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cNF")]
    public required string CNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi mod")]
    public required TModNFeABI Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpNF")]
    public required string TpNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gModNat,omitempty")]
    public TGModNat? GModNat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nSiteAutoriz")]
    public required string NSiteAutoriz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi finNFe")]
    public required string FinNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpPagAnt,omitempty")]
    public string? TpPagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi procEmi")]
    public required string ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gCont,omitempty")]
    public TGCont? GCont { get; init; }
}
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImovel {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tipo")]
    public required string Tipo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cadastro")]
    public required TCadastroImovel Cadastro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi espImovel")]
    public required string EspImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xOutrosEspecies,omitempty")]
    public string? XOutrosEspecies { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi enquadramento")]
    public required string Enquadramento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi enderImovel")]
    public required TEndereco EnderImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi obsLocalImovel,omitempty")]
    public string? ObsLocalImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi areaTotal,omitempty")]
    public TDec1302? AreaTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi uAreaTotal,omitempty")]
    public string? UAreaTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cartorioRegistro,omitempty")]
    public string? CartorioRegistro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi matricTransc,omitempty")]
    public string? MatricTransc { get; init; }
}
public sealed class TInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infCpl,omitempty")]
    public string? InfCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi obsCont,omitempty")]
    public required TObs[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi obsFisco,omitempty")]
    public required TObs[] ObsFisco { get; init; }
}
public sealed class TInfNFeABI {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeABI Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required ID ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi ide")]
    public required TIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi NFref,omitempty")]
    public required TNFref[] NFref { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gPagAntecipado,omitempty")]
    public TGPagAntecipado? GPagAntecipado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi emit")]
    public required TEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi transmit,omitempty")]
    public required TTransmit[] Transmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi adquirente,omitempty")]
    public required TAdquirente[] Adquirente { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi imovel,omitempty")]
    public TImovel? Imovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi autXML,omitempty")]
    public required TAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infOper,omitempty")]
    public TInfOper? InfOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gInfTrib,omitempty")]
    public TGInfTrib? GInfTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gInfTribTransic,omitempty")]
    public TGInfTribTransic? GInfTribTransic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pag,omitempty")]
    public TPag? Pag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi total,omitempty")]
    public TTotal? Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infAdic,omitempty")]
    public TInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infRespTec")]
    public required TInfRespTec InfRespTec { get; init; }
}
public sealed class TInfNFeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi qrCode")]
    public required string QRCode { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi urlChave")]
    public required string URLChave { get; init; }
}
public sealed class TInfOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pTransImovel,omitempty")]
    public TDec0304? PTransImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTotalOperacao")]
    public required TDec1302 VTotalOperacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indTorna,omitempty")]
    public string? IndTorna { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gTorna,omitempty")]
    public GTorna? GTorna { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIncorpLote,omitempty")]
    public TGIncorpLote? GIncorpLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gRedAjusteImovel,omitempty")]
    public TGRedAjusteImovel? GRedAjusteImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indRedSocial,omitempty")]
    public string? IndRedSocial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedSocial,omitempty")]
    public TDec0702? VRedSocial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi instrumento")]
    public required TInstrumento Instrumento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indIntermedCorret,omitempty")]
    public string? IndIntermedCorret { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi gIntermedCorret,omitempty")]
    public required TGIntermedCorret[] GIntermedCorret { get; init; }
}
public sealed class TInfRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi fone")]
    public required string Fone { get; init; }
}
public sealed class TInstrumento {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpInstrumento")]
    public required string TpInstrumento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xOutrosInst,omitempty")]
    public string? XOutrosInst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dtInstrumento")]
    public required TDate DtInstrumento { get; init; }
}
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModNFeABI(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNFeABI {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infNFeABI")]
    public required TInfNFeABI InfNFeABI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infNFeSupl")]
    public required TInfNFeSupl InfNFeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TNFref {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi refNFeABI")]
    public required TChNFeABI RefNFeABI { get; init; }
}
public readonly record struct TNSU(string Value);
public sealed class TObs {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required String XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TPag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi detPagImovel,omitempty")]
    public required TDetPagImovel[] DetPagImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi detPagIncorpLote,omitempty")]
    public required TDetPagIncorpLote[] DetPagIncorpLote { get; init; }
}
public readonly record struct TProt(string Value);
public sealed class TProtNFeABIInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi verAplic")]
    public required string VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi chNFeABI")]
    public required TChNFeABI ChNFeABI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xMotivo")]
    public required string XMotivo { get; init; }
}
public sealed class TProtNFeABI {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeABI Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi infProt")]
    public required TProtNFeABIInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRetNFeABI {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeABI Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi verAplic")]
    public required string VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xMotivo")]
    public required string XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty")]
    public TProtNFeABI? ProtNFeABI { get; init; }
}
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public sealed class TTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vTotalOperacao,omitempty")]
    public TDec1302? VTotalOperacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty")]
    public TDec1302? VOperacIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi tribTot")]
    public required TTribTot TribTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vNF")]
    public required TDec1302 VNF { get; init; }
}
public sealed class TTransmit {
    [FiscalTributarioBrasil.XmlField("nTransmit,attr")]
    public required string NTransmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty")]
    public string? IndDeclarante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi enderTransmit,omitempty")]
    public TEndereco? EnderTransmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi pTransIndiv,omitempty")]
    public TDec0304? PTransIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty")]
    public string? IndContrib { get; init; }
}
public sealed class TTribTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv")]
    public required TDec1302 VRedAjusteIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv")]
    public required TDec1302 VRedSocialIndiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSUF")]
    public required TDec1302 VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vIBSMun")]
    public required TDec1302 VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi vCBS")]
    public required TDec1302 VCBS { get; init; }
}
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerNFeABI(string Value);
public readonly record struct Tano(string Value);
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
public sealed class NFeABI {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi NFeABI")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TNFeABI Content { get; init; }
}
public sealed class NFeABIProcContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeABI Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi NFeABI")]
    public required TNFeABI NFeABI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi protNFeABI")]
    public required TProtNFeABI ProtNFeABI { get; init; }
}
public sealed class NFeABIProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfeabi nfeabiProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required NFeABIProcContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
