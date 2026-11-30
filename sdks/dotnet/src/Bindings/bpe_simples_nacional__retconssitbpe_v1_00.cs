#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_bpe_simples_nacional__retconssitbpe_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAmb(string Value);
public sealed class TBPeInfBPeIdeGMultaJuros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPeRef")]
    public required TChDFe ChBPeRef { get; init; }
}
public sealed class TBPeInfBPeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe mod")]
    public required TModBPe Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nBP")]
    public required TNF NBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBP")]
    public required string CBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe modal")]
    public required string Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpBPe")]
    public required string TpBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indPres")]
    public required TIndPres IndPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFIni")]
    public required TUFSemEX UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunIni")]
    public required TCodMunIBGE CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFFim")]
    public required TUF UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunFim")]
    public required TCodMunIBGE CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty")]
    public TBPeInfBPeIdeGMultaJuros? GMultaJuros { get; init; }
}
public sealed class TBPeInfBPeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IE")]
    public required string IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNAE,omitempty")]
    public string? CNAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CRT")]
    public required string CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe TAR,omitempty")]
    public string? TAR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TBPeInfBPeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderComp")]
    public required TEndereco EnderComp { get; init; }
}
public sealed class TBPeInfBPeAgencia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderAgencia")]
    public required TEndereco EnderAgencia { get; init; }
}
public sealed class TBPeInfBPeInfBPeSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe")]
    public required TChDFe ChBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpSub")]
    public required TTipoSubstituicao TpSub { get; init; }
}
public sealed class TBPeInfBPeInfPassagemInfPassageiro {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpDoc")]
    public required TDoc TpDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xDoc,omitempty")]
    public string? XDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dNasc,omitempty")]
    public string? DNasc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TBPeInfBPeInfPassagem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cLocOrig")]
    public required string CLocOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xLocOrig")]
    public required string XLocOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cLocDest")]
    public required string CLocDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xLocDest")]
    public required string XLocDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEmb")]
    public required TDateTimeUTC DhEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhValidade")]
    public required TDateTimeUTC DhValidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty")]
    public TBPeInfBPeInfPassagemInfPassageiro? InfPassageiro { get; init; }
}
public sealed class TBPeInfBPeInfViagemInfTravessia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpVeiculo")]
    public required string TpVeiculo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe sitVeiculo")]
    public required string SitVeiculo { get; init; }
}
public sealed class TBPeInfBPeInfViagem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cPercurso")]
    public required string CPercurso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xPercurso")]
    public required string XPercurso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpViagem")]
    public required string TpViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAcomodacao")]
    public required string TpAcomodacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpTrecho")]
    public required string TpTrecho { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhViagem")]
    public required TDateTimeUTC DhViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhConexao,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe prefixo,omitempty")]
    public string? Prefixo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe poltrona,omitempty")]
    public string? Poltrona { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe plataforma,omitempty")]
    public string? Plataforma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infTravessia,omitempty")]
    public TBPeInfBPeInfViagemInfTravessia? InfTravessia { get; init; }
}
public sealed class TBPeInfBPeInfValorBPeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpComp")]
    public required string TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vComp")]
    public required TDec1302 VComp { get; init; }
}
public sealed class TBPeInfBPeInfValorBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBP")]
    public required TDec1302 VBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty")]
    public TDec1302? VBPLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDesconto")]
    public required TDec1302 VDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vPgto")]
    public required TDec1302 VPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTroco")]
    public required TDec1302 VTroco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty")]
    public string? TpDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xDesconto,omitempty")]
    public string? XDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cDesconto,omitempty")]
    public string? CDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe Comp,omitempty")]
    public required TBPeInfBPeInfValorBPeComp[] Comp { get; init; }
}
public sealed class TBPeInfBPeImpICMSUFFim {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBCUFFim")]
    public required TDec1302 VBCUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pFCPUFFim")]
    public required TDec0302 PFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pICMSUFFim")]
    public required TDec0302 PICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pICMSInter")]
    public required TDec0302 PICMSInter { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vFCPUFFim")]
    public required TDec1302 VFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMSUFFim")]
    public required TDec1302 VICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMSUFIni")]
    public required TDec1302 VICMSUFIni { get; init; }
}
public sealed class TBPeInfBPeImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS")]
    public required TImp ICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMSUFFim,omitempty")]
    public TBPeInfBPeImpICMSUFFim? ICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty")]
    public TTribBPe? IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TBPeInfBPePagCard {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpIntegra")]
    public required string TpIntegra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tBand,omitempty")]
    public string? TBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xBand,omitempty")]
    public string? XBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cAut,omitempty")]
    public string? CAut { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty")]
    public string? NsuTrans { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nsuHost,omitempty")]
    public string? NsuHost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nParcelas,omitempty")]
    public string? NParcelas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdCard,omitempty")]
    public string? InfAdCard { get; init; }
}
public sealed class TBPeInfBPePag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tPag")]
    public required string TPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xPag,omitempty")]
    public string? XPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nDocPag,omitempty")]
    public string? NDocPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vPag")]
    public required TDec1302 VPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe card,omitempty")]
    public TBPeInfBPePagCard? Card { get; init; }
}
public sealed class TBPeInfBPePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TBPeInfBPeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TBPeInfBPeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infCpl,omitempty")]
    public string? InfCpl { get; init; }
}
public sealed class TBPeInfBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ide")]
    public required TBPeInfBPeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe emit")]
    public required TBPeInfBPeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe comp,omitempty")]
    public TBPeInfBPeComp? Comp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe agencia,omitempty")]
    public TBPeInfBPeAgencia? Agencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty")]
    public TBPeInfBPeInfBPeSub? InfBPeSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infPassagem")]
    public required TBPeInfBPeInfPassagem InfPassagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infViagem,omitempty")]
    public required TBPeInfBPeInfViagem[] InfViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infValorBPe")]
    public required TBPeInfBPeInfValorBPe InfValorBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe imp")]
    public required TBPeInfBPeImp Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pag,omitempty")]
    public required TBPeInfBPePag[] Pag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty")]
    public TBPeInfBPePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe autXML,omitempty")]
    public required TBPeInfBPeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdic,omitempty")]
    public TBPeInfBPeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
}
public sealed class TBPeInfBPeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qrCodBPe")]
    public required string QRCodBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe boardPassBPe,omitempty")]
    public string? BoardPassBPe { get; init; }
}
public sealed class TBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPe")]
    public required TBPeInfBPe InfBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPeSupl")]
    public required TBPeInfBPeSupl InfBPeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TBPeTAInfBPeIdeGMultaJuros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPeRef")]
    public required TChDFe ChBPeRef { get; init; }
}
public sealed class TBPeTAInfBPeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe mod")]
    public required TModBPe Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nBP")]
    public required TNF NBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBP")]
    public required string CBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe modal")]
    public required string Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpBPe")]
    public required string TpBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpCompra")]
    public required string TpCompra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indPres")]
    public required TIndPres IndPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFIni")]
    public required TUFSemEX UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunIni")]
    public required TCodMunIBGE CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFFim")]
    public required TUF UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunFim")]
    public required TCodMunIBGE CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nroBPIATA,omitempty")]
    public string? NroBPIATA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty")]
    public TBPeTAInfBPeIdeGMultaJuros? GMultaJuros { get; init; }
}
public sealed class TBPeTAInfBPeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CRT")]
    public required string CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TBPeTAInfBPeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderComp,omitempty")]
    public TEndereco? EnderComp { get; init; }
}
public sealed class TBPeTAInfBPeAgencia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderAgencia")]
    public required TEndereco EnderAgencia { get; init; }
}
public sealed class TBPeTAInfBPeInfBPeSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe")]
    public required TChDFe ChBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpSub")]
    public required TTipoSubstituicaoTA TpSub { get; init; }
}
public sealed class TBPeTAInfBPeInfPassagemInfPassageiro {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpDoc")]
    public required TDoc TpDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xDoc,omitempty")]
    public string? XDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dNasc,omitempty")]
    public string? DNasc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TBPeTAInfBPeInfPassagem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEmb")]
    public required TDateTimeUTC DhEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhValidade")]
    public required TDateTimeUTC DhValidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty")]
    public TBPeTAInfBPeInfPassagemInfPassageiro? InfPassageiro { get; init; }
}
public sealed class TBPeTAInfBPeInfViagem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nroVoo")]
    public required string NroVoo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe SiglaCiaOperVoo")]
    public required string SiglaCiaOperVoo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpViagem")]
    public required string TpViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cAeroOrig")]
    public required string CAeroOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cAeroDest")]
    public required string CAeroDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAcomodacao")]
    public required string TpAcomodacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpTrecho")]
    public required string TpTrecho { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhViagem")]
    public required TDateTimeUTC DhViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhConexao,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
}
public sealed class TBPeTAInfBPeInfValorBPeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpComp")]
    public required string TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vComp")]
    public required TDec1302 VComp { get; init; }
}
public sealed class TBPeTAInfBPeInfValorBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBP")]
    public required TDec1302 VBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty")]
    public TDec1302? VBPLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDesconto")]
    public required TDec1302 VDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vPgto")]
    public required TDec1302 VPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTroco")]
    public required TDec1302 VTroco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty")]
    public string? TpDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xDesconto,omitempty")]
    public string? XDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cDesconto,omitempty")]
    public string? CDesconto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe Comp,omitempty")]
    public required TBPeTAInfBPeInfValorBPeComp[] Comp { get; init; }
}
public sealed class TBPeTAInfBPeImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IBSCBS")]
    public required TTribBPe IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vINSSRet,omitempty")]
    public TDec1302? VINSSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotDFe")]
    public required TDec1302 VTotDFe { get; init; }
}
public sealed class TBPeTAInfBPePagCard {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpIntegra")]
    public required string TpIntegra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tBand,omitempty")]
    public string? TBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xBand,omitempty")]
    public string? XBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cAut,omitempty")]
    public string? CAut { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty")]
    public string? NsuTrans { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nsuHost,omitempty")]
    public string? NsuHost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nParcelas,omitempty")]
    public string? NParcelas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdCard,omitempty")]
    public string? InfAdCard { get; init; }
}
public sealed class TBPeTAInfBPePag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tPag")]
    public required string TPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xPag,omitempty")]
    public string? XPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nDocPag,omitempty")]
    public string? NDocPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vPag")]
    public required TDec1302 VPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe card,omitempty")]
    public TBPeTAInfBPePagCard? Card { get; init; }
}
public sealed class TBPeTAInfBPePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TBPeTAInfBPeInfBPeVinculado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPeMultiplo")]
    public required TChDFe ChBPeMultiplo { get; init; }
}
public sealed class TBPeTAInfBPeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TBPeTAInfBPeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infCpl,omitempty")]
    public string? InfCpl { get; init; }
}
public sealed class TBPeTAInfBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ide")]
    public required TBPeTAInfBPeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe emit")]
    public required TBPeTAInfBPeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe comp,omitempty")]
    public TBPeTAInfBPeComp? Comp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe agencia,omitempty")]
    public TBPeTAInfBPeAgencia? Agencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty")]
    public TBPeTAInfBPeInfBPeSub? InfBPeSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infPassagem")]
    public required TBPeTAInfBPeInfPassagem InfPassagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infViagem,omitempty")]
    public required TBPeTAInfBPeInfViagem[] InfViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infValorBPe,omitempty")]
    public TBPeTAInfBPeInfValorBPe? InfValorBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe imp,omitempty")]
    public TBPeTAInfBPeImp? Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pag,omitempty")]
    public required TBPeTAInfBPePag[] Pag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty")]
    public TBPeTAInfBPePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPeVinculado,omitempty")]
    public TBPeTAInfBPeInfBPeVinculado? InfBPeVinculado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe autXML,omitempty")]
    public required TBPeTAInfBPeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdic,omitempty")]
    public TBPeTAInfBPeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
}
public sealed class TBPeTAInfBPeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qrCodBPe")]
    public required string QRCodBPe { get; init; }
}
public sealed class TBPeTA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPe")]
    public required TBPeTAInfBPe InfBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPeSupl")]
    public required TBPeTAInfBPeSupl InfBPeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TBPeTMInfBPeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe mod")]
    public required TModBPe Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nBP")]
    public required TNF NBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBP")]
    public required string CBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe modal")]
    public required string Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dCompet")]
    public required TData DCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpBPe")]
    public required TTipoBPeTM TpBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CFOP")]
    public required TCFOP CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indFornecimento,omitempty")]
    public string? IndFornecimento { get; init; }
}
public sealed class TBPeTMInfBPeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IE")]
    public required string IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNAE,omitempty")]
    public string? CNAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CRT")]
    public required string CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe TAR,omitempty")]
    public string? TAR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TBPeTMInfBPeDetBPeTMDetImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS")]
    public required TImp ICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty")]
    public TTribBPe? IBSCBS { get; init; }
}
public sealed class TBPeTMInfBPeDetBPeTMDetComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qComp")]
    public required string QComp { get; init; }
}
public sealed class TBPeTMInfBPeDetBPeTMDet {
    [FiscalTributarioBrasil.XmlField("nViagem,attr")]
    public required string NViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunIni")]
    public required TCodMunIBGE CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMunFim,omitempty")]
    public TCodMunIBGE? CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nContInicio,omitempty")]
    public string? NContInicio { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nContFim,omitempty")]
    public string? NContFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qPass")]
    public required string QPass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBP")]
    public required TDec1302 VBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty")]
    public TDec1302? VBPLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe imp")]
    public required TBPeTMInfBPeDetBPeTMDetImp Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe Comp,omitempty")]
    public required TBPeTMInfBPeDetBPeTMDetComp[] Comp { get; init; }
}
public sealed class TBPeTMInfBPeDetBPeTM {
    [FiscalTributarioBrasil.XmlField("idEqpCont,attr")]
    public required string IDEqpCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFIniViagem")]
    public required TUFSemEX UFIniViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UFFimViagem,omitempty")]
    public TUFSemEX? UFFimViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe placa,omitempty")]
    public TPlaca? Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe prefixo,omitempty")]
    public string? Prefixo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe det,omitempty")]
    public required TBPeTMInfBPeDetBPeTMDet[] Det { get; init; }
}
public sealed class TBPeTMInfBPeTotalICMSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMS")]
    public required TDec1302 VICMS { get; init; }
}
public sealed class TBPeTMInfBPeTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qPass")]
    public required string QPass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBP")]
    public required TDec1302 VBP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty")]
    public TDec1302? VBPLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMSTot")]
    public required TBPeTMInfBPeTotalICMSTot ICMSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe IBSCBSTot,omitempty")]
    public TIBSCBSTot? IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TBPeTMInfBPePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TBPeTMInfBPeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TBPeTMInfBPeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infCpl,omitempty")]
    public string? InfCpl { get; init; }
}
public sealed class TBPeTMInfBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ide")]
    public required TBPeTMInfBPeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe emit")]
    public required TBPeTMInfBPeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe detBPeTM,omitempty")]
    public required TBPeTMInfBPeDetBPeTM[] DetBPeTM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe total")]
    public required TBPeTMInfBPeTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty")]
    public TBPeTMInfBPePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe autXML,omitempty")]
    public required TBPeTMInfBPeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infAdic,omitempty")]
    public TBPeTMInfBPeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
}
public sealed class TBPeTM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infBPe")]
    public required TBPeTMInfBPe InfBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCST(string Value);
public readonly record struct TCFOP(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TChDFeRTC(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBaseRTC(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJRTC(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCompetApur(string Value);
public sealed class TCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TConsSitBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerConsSitBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xServ")]
    public required TServ XServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe")]
    public required TChDFe ChBPe { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBSCredPres,omitempty")]
    public TCredPres? GCBSCredPres { get; init; }
}
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec1104RTC(string Value);
public readonly record struct TDec1302RTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec030204RTC(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104OpRTC(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public sealed class TDevTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TDoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UF")]
    public required TUFSemEX UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe email,omitempty")]
    public TEmail? Email { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEnviBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe idLote")]
    public required TIDLote IDLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe BPe")]
    public required TBPe BPe { get; init; }
}
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TEventoInfEventoDetEvento {
    [FiscalTributarioBrasil.XmlField("versaoEvento,attr")]
    public required string VersaoEvento { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe")]
    public required TChDFe ChBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhEvento")]
    public required TDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEvento")]
    public required string TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nSeqEvento")]
    public required string NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe detEvento")]
    public required TEventoInfEventoDetEvento DetEvento { get; init; }
}
public sealed class TEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infEvento")]
    public required TEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TForPag(string Value);
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribSN,omitempty")]
    public TIBSCBSTotGTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImpICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMS")]
    public required TDec1302 VICMS { get; init; }
}
public sealed class TImpICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS45 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pRedBC,omitempty")]
    public TDec0302Opc? PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCred,omitempty")]
    public TDec1302? VCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indSN")]
    public required string IndSN { get; init; }
}
public sealed class TImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS00,omitempty")]
    public TImpICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS20,omitempty")]
    public TImpICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS45,omitempty")]
    public TImpICMS45? ICMS45 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMS90,omitempty")]
    public TImpICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe ICMSSN,omitempty")]
    public TImpICMSSN? ICMSSN { get; init; }
}
public readonly record struct TIndDoacao(string Value);
public readonly record struct TIndPres(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModBPe(string Value);
public readonly record struct TModal(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TOperCompraGov(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public readonly record struct TPlaca(string Value);
public readonly record struct TProcEmi(string Value);
public sealed class TProcEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe eventoBPe")]
    public required TEvento EventoBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe retEventoBPe")]
    public required TRetEvento RetEventoBPe { get; init; }
}
public readonly record struct TProt(string Value);
public sealed class TProtBPeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe")]
    public required TChDFe ChBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtBPeInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infProt")]
    public required TProtBPeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infFisco,omitempty")]
    public TProtBPeInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRBSN(string Value);
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public readonly record struct TRegimeIBSCBS(string Value);
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TRetBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe protBPe,omitempty")]
    public TProtBPe? ProtBPe { get; init; }
}
public sealed class TRetConsSitBPe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerConsSitBPe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe protBPe,omitempty")]
    public required TProtBPe[] ProtBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe procEventoBPe,omitempty")]
    public required TProcEvento[] ProcEventoBPe { get; init; }
}
public sealed class TRetEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public string? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe chBPe,omitempty")]
    public TChDFe? ChBPe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpEvento,omitempty")]
    public string? TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xEvento,omitempty")]
    public string? XEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nSeqEvento,omitempty")]
    public string? NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhRegEvento,omitempty")]
    public TDateTimeUTC? DhRegEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe nProt,omitempty")]
    public TProt? NProt { get; init; }
}
public sealed class TRetEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe infEvento")]
    public required TRetEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public readonly record struct TTime(string Value);
public readonly record struct TTipoBPe(string Value);
public readonly record struct TTipoBPeTM(string Value);
public readonly record struct TTipoOper(string Value);
public readonly record struct TTipoServ(string Value);
public readonly record struct TTipoSubstituicao(string Value);
public readonly record struct TTipoSubstituicaoTA(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TTribSNGIBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pIBSSN")]
    public required TDec030204RTC PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
}
public sealed class TTribSNGCBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe pCBSSN")]
    public required TDec030204RTC PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gIBSSN,omitempty")]
    public TTribSNGIBSSN? GIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe gCBSSN,omitempty")]
    public TTribSNGCBSSN? GCBSSN { get; init; }
}
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerBPe(string Value);
public readonly record struct TVerConsSitBPe(string Value);
public readonly record struct TVerEvento(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TcClassTrib(string Value);
public readonly record struct TcCredPres(string Value);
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
public readonly record struct GYearMonth(string Value);
public readonly record struct String(string Value);
public sealed class RetConsSitBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe retConsSitBPe")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TRetConsSitBPe Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
