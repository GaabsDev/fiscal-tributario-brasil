#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_mdfe__mdfemodalrodoviario_v3_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCIOT(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChCTe(string Value);
public readonly record struct TChMDFe(string Value);
public readonly record struct TChNFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public readonly record struct TEmit(string Value);
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModMD(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProt(string Value);
public readonly record struct TRNTRC(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTransp(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TtipoUnidCarga(string Value);
public readonly record struct TtipoUnidTransp(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct String(string Value);
public sealed class RodoContentInfANTTInfCIOT {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CIOT,omitempty")]
    public string? CIOT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
}
public sealed class RodoContentInfANTTValePedDisp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJForn")]
    public required string CNPJForn { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJPg,omitempty")]
    public TCNPJOpc? CNPJPg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPFPg,omitempty")]
    public TCPF? CPFPg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nCompra,omitempty")]
    public string? NCompra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vValePed")]
    public required TDec1302 VValePed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpValePed,omitempty")]
    public string? TpValePed { get; init; }
}
public sealed class RodoContentInfANTTValePed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe disp,omitempty")]
    public required RodoContentInfANTTValePedDisp[] Disp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe categCombVeic,omitempty")]
    public string? CategCombVeic { get; init; }
}
public sealed class RodoContentInfANTTInfContratanteInfContrato {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe NroContrato")]
    public required string NroContrato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vContratoGlobal")]
    public required TDec1302Opc VContratoGlobal { get; init; }
}
public sealed class RodoContentInfANTTInfContratante {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infContrato,omitempty")]
    public RodoContentInfANTTInfContratanteInfContrato? InfContrato { get; init; }
}
public sealed class RodoContentInfANTTInfPagComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpComp")]
    public required string TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vComp")]
    public required TDec1302 VComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xComp,omitempty")]
    public string? XComp { get; init; }
}
public sealed class RodoContentInfANTTInfPagInfPrazo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nParcela")]
    public required string NParcela { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dVenc")]
    public required TData DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vParcela")]
    public required TDec1302Opc VParcela { get; init; }
}
public sealed class RodoContentInfANTTInfPagInfBanc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe codBanco,omitempty")]
    public string? CodBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty")]
    public string? CodAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty")]
    public TCNPJOpc? CNPJIPEF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PIX,omitempty")]
    public string? PIX { get; init; }
}
public sealed class RodoContentInfANTTInfPag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Comp,omitempty")]
    public required RodoContentInfANTTInfPagComp[] Comp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vContrato")]
    public required TDec1302 VContrato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indAltoDesemp,omitempty")]
    public string? IndAltoDesemp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indPag")]
    public required string IndPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty")]
    public TDec1302? VAdiant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty")]
    public string? IndAntecipaAdiant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty")]
    public required RodoContentInfANTTInfPagInfPrazo[] InfPrazo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty")]
    public string? TpAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infBanc")]
    public required RodoContentInfANTTInfPagInfBanc InfBanc { get; init; }
}
public sealed class RodoContentInfANTT {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RNTRC,omitempty")]
    public TRNTRC? RNTRC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infCIOT,omitempty")]
    public required RodoContentInfANTTInfCIOT[] InfCIOT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe valePed,omitempty")]
    public RodoContentInfANTTValePed? ValePed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infContratante,omitempty")]
    public required RodoContentInfANTTInfContratante[] InfContratante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPag,omitempty")]
    public required RodoContentInfANTTInfPag[] InfPag { get; init; }
}
public sealed class RodoContentVeicTracaoProp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RNTRC")]
    public required TRNTRC RNTRC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpProp")]
    public required string TpProp { get; init; }
}
public sealed class RodoContentVeicTracaoCondutor {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF")]
    public required TCPF CPF { get; init; }
}
public sealed class RodoContentVeicTracao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cInt,omitempty")]
    public string? CInt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe placa")]
    public required string Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty")]
    public string? RENAVAM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tara")]
    public required string Tara { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe capKG,omitempty")]
    public string? CapKG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe capM3,omitempty")]
    public string? CapM3 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe prop,omitempty")]
    public RodoContentVeicTracaoProp? Prop { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe condutor,omitempty")]
    public required RodoContentVeicTracaoCondutor[] Condutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpRod")]
    public required string TpRod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpCar")]
    public required string TpCar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF,omitempty")]
    public TUF? UF { get; init; }
}
public sealed class RodoContentVeicReboqueProp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RNTRC")]
    public required TRNTRC RNTRC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpProp")]
    public required string TpProp { get; init; }
}
public sealed class RodoContentVeicReboque {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cInt,omitempty")]
    public string? CInt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe placa")]
    public required string Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty")]
    public string? RENAVAM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tara")]
    public required string Tara { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe capKG")]
    public required string CapKG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe capM3,omitempty")]
    public string? CapM3 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe prop,omitempty")]
    public RodoContentVeicReboqueProp? Prop { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpCar")]
    public required string TpCar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF,omitempty")]
    public TUF? UF { get; init; }
}
public sealed class RodoContentLacRodo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nLacre")]
    public required string NLacre { get; init; }
}
public sealed class RodoContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infANTT,omitempty")]
    public RodoContentInfANTT? InfANTT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe veicTracao")]
    public required RodoContentVeicTracao VeicTracao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe veicReboque,omitempty")]
    public required RodoContentVeicReboque[] VeicReboque { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe codAgPorto,omitempty")]
    public string? CodAgPorto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe lacRodo,omitempty")]
    public required RodoContentLacRodo[] LacRodo { get; init; }
}
public sealed class Rodo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe rodo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required RodoContent Content { get; init; }
}
