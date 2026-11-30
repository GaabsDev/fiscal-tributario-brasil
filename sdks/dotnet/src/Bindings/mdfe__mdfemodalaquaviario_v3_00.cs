#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_mdfe__mdfemodalaquaviario_v3_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChCTe(string Value);
public readonly record struct TChMDFe(string Value);
public readonly record struct TChNFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TContainer(string Value);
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
public readonly record struct TEmail(string Value);
public readonly record struct TEmit(string Value);
public sealed class TEndOrg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe fone,omitempty")]
    public string? Fone { get; init; }
}
public sealed class TEndReEnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEnderFer {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro,omitempty")]
    public string? Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro,omitempty")]
    public string? XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xPais,omitempty")]
    public string? XPais { get; init; }
}
public sealed class TEndernac {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public sealed class TEnviMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idLote")]
    public required TIDLote IDLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe MDFe")]
    public required TMDFe MDFe { get; init; }
}
public readonly record struct TIPv4(string Value);
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public sealed class TLocal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public readonly record struct TLongitude(string Value);
public sealed class TMDFeInfMDFeIdeInfMunCarrega {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMunCarrega")]
    public required TCodMunIBGE CMunCarrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMunCarrega")]
    public required string XMunCarrega { get; init; }
}
public sealed class TMDFeInfMDFeIdeInfPercurso {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UFPer")]
    public required TUF UFPer { get; init; }
}
public sealed class TMDFeInfMDFeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpEmit")]
    public required TEmit TpEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpTransp,omitempty")]
    public TTransp? TpTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe mod")]
    public required TModMD Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nMDF")]
    public required TNF NMDF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMDF")]
    public required string CMDF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe modal")]
    public required TModalMD Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe procEmi")]
    public required string ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UFIni")]
    public required TUF UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UFFim")]
    public required TUF UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infMunCarrega,omitempty")]
    public required TMDFeInfMDFeIdeInfMunCarrega[] InfMunCarrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPercurso,omitempty")]
    public required TMDFeInfMDFeIdeInfPercurso[] InfPercurso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhIniViagem,omitempty")]
    public TDateTimeUTC? DhIniViagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indCanalVerde,omitempty")]
    public string? IndCanalVerde { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indCarregaPosterior,omitempty")]
    public string? IndCarregaPosterior { get; init; }
}
public sealed class TMDFeInfMDFeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
}
public sealed class TMDFeInfMDFeInfModal {
    [FiscalTributarioBrasil.XmlField("versaoModal,attr")]
    public required string VersaoModal { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nONU")]
    public required string NONU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty")]
    public string? XNomeAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty")]
    public string? XClaRisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe grEmb,omitempty")]
    public string? GrEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qTotProd")]
    public required string QTotProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty")]
    public string? QVolTipo { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qtdTotal")]
    public required TDec1104 QtdTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qtdParcial")]
    public required TDec1104 QtdParcial { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chNFe")]
    public required TChCTe ChNFe { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chCTe")]
    public required TChCTe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty")]
    public TSegCodBarra? SegCodBarra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty")]
    public string? IndReentrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe peri,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri[] Peri { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infEntregaParcial,omitempty")]
    public TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial? InfEntregaParcial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indPrestacaoParcial,omitempty")]
    public string? IndPrestacaoParcial { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infNFePrestParcial,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial[] InfNFePrestParcial { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nONU")]
    public required string NONU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty")]
    public string? XNomeAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty")]
    public string? XClaRisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe grEmb,omitempty")]
    public string? GrEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qTotProd")]
    public required string QTotProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty")]
    public string? QVolTipo { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chNFe")]
    public required TChNFe ChNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty")]
    public TSegCodBarra? SegCodBarra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty")]
    public string? IndReentrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe peri,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri[] Peri { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nONU")]
    public required string NONU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty")]
    public string? XNomeAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty")]
    public string? XClaRisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe grEmb,omitempty")]
    public string? GrEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qTotProd")]
    public required string QTotProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty")]
    public string? QVolTipo { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chMDFe")]
    public required TChNFe ChMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty")]
    public string? IndReentrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe peri,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri[] Peri { get; init; }
}
public sealed class TMDFeInfMDFeInfDocInfMunDescarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMunDescarga")]
    public required TCodMunIBGE CMunDescarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMunDescarga")]
    public required string XMunDescarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infCTe,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfCTe[] InfCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infNFe,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfNFe[] InfNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infMDFeTransp,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp[] InfMDFeTransp { get; init; }
}
public sealed class TMDFeInfMDFeInfDoc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infMunDescarga,omitempty")]
    public required TMDFeInfMDFeInfDocInfMunDescarga[] InfMunDescarga { get; init; }
}
public sealed class TMDFeInfMDFeSegInfResp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe respSeg")]
    public required string RespSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TMDFeInfMDFeSegInfSeg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xSeg")]
    public required string XSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
}
public sealed class TMDFeInfMDFeSeg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infResp")]
    public required TMDFeInfMDFeSegInfResp InfResp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infSeg,omitempty")]
    public TMDFeInfMDFeSegInfSeg? InfSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nApol,omitempty")]
    public string? NApol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nAver,omitempty")]
    public required string[] NAver { get; init; }
}
public sealed class TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe latitude,omitempty")]
    public TLatitude? Latitude { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe longitude,omitempty")]
    public TLongitude? Longitude { get; init; }
}
public sealed class TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe latitude,omitempty")]
    public TLatitude? Latitude { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe longitude,omitempty")]
    public TLongitude? Longitude { get; init; }
}
public sealed class TMDFeInfMDFeProdPredInfLotacao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infLocalCarrega")]
    public required TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega InfLocalCarrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infLocalDescarrega")]
    public required TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega InfLocalDescarrega { get; init; }
}
public sealed class TMDFeInfMDFeProdPred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpCarga")]
    public required string TpCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cEAN,omitempty")]
    public string? CEAN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe NCM,omitempty")]
    public string? NCM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infLotacao,omitempty")]
    public TMDFeInfMDFeProdPredInfLotacao? InfLotacao { get; init; }
}
public sealed class TMDFeInfMDFeTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qCTe,omitempty")]
    public string? QCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qNFe,omitempty")]
    public string? QNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qMDFe,omitempty")]
    public string? QMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vCarga")]
    public required TDec1302 VCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cUnid")]
    public required string CUnid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qCarga")]
    public required TDec1104 QCarga { get; init; }
}
public sealed class TMDFeInfMDFeLacres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TMDFeInfMDFeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TMDFeInfMDFeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infCpl,omitempty")]
    public string? InfCpl { get; init; }
}
public sealed class TMDFeInfMDFeInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TMDFeInfMDFeInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TMDFeInfMDFeInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PAASignature")]
    public required TMDFeInfMDFeInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TMDFeInfMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe ide")]
    public required TMDFeInfMDFeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe emit")]
    public required TMDFeInfMDFeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infModal")]
    public required TMDFeInfMDFeInfModal InfModal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infDoc")]
    public required TMDFeInfMDFeInfDoc InfDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe seg,omitempty")]
    public required TMDFeInfMDFeSeg[] Seg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe prodPred,omitempty")]
    public TMDFeInfMDFeProdPred? ProdPred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tot")]
    public required TMDFeInfMDFeTot Tot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe lacres,omitempty")]
    public required TMDFeInfMDFeLacres[] Lacres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe autXML,omitempty")]
    public required TMDFeInfMDFeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infAdic,omitempty")]
    public TMDFeInfMDFeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty")]
    public TMDFeInfMDFeInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPAA,omitempty")]
    public TMDFeInfMDFeInfPAA? InfPAA { get; init; }
}
public sealed class TMDFeInfMDFeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qrCodMDFe")]
    public required string QRCodMDFe { get; init; }
}
public sealed class TMDFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infMDFe")]
    public required TMDFeInfMDFe InfMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infMDFeSupl,omitempty")]
    public TMDFeInfMDFeSupl? InfMDFeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TMed(string Value);
public readonly record struct TModDoc(string Value);
public readonly record struct TModMD(string Value);
public readonly record struct TModalMD(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNFeNFInfNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chNFe")]
    public required TChNFe ChNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PIN,omitempty")]
    public TPIN? PIN { get; init; }
}
public sealed class TNFeNFInfNFEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public sealed class TNFeNFInfNFDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe UF")]
    public required TUF UF { get; init; }
}
public sealed class TNFeNFInfNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe emi")]
    public required TNFeNFInfNFEmi Emi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dest")]
    public required TNFeNFInfNFDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nNF")]
    public required string NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dEmi")]
    public required TData DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PIN,omitempty")]
    public TPIN? PIN { get; init; }
}
public sealed class TNFeNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infNFe,omitempty")]
    public TNFeNFInfNFe? InfNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infNF,omitempty")]
    public TNFeNFInfNF? InfNF { get; init; }
}
public readonly record struct TNSU(string Value);
public readonly record struct TPIN(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtMDFeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chMDFe")]
    public required TChMDFe ChMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtMDFeInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infProt")]
    public required TProtMDFeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infFisco,omitempty")]
    public TProtMDFeInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TRetEnviMDFeInfRec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nRec")]
    public required TRec NRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhRecbto")]
    public required DateTime DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tMed")]
    public required string TMed { get; init; }
}
public sealed class TRetEnviMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required RawElement TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infRec,omitempty")]
    public TRetEnviMDFeInfRec? InfRec { get; init; }
}
public sealed class TRetMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required RawElement TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe protMDFe,omitempty")]
    public TProtMDFe? ProtMDFe { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTime(string Value);
public readonly record struct TTransp(string Value);
public readonly record struct TUF(string Value);
public sealed class TUnidCargaLacUnidCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TUnidCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpUnidCarga")]
    public required TtipoUnidCarga TpUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idUnidCarga")]
    public required TContainer IDUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe lacUnidCarga,omitempty")]
    public required TUnidCargaLacUnidCarga[] LacUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty")]
    public string? QtdRat { get; init; }
}
public sealed class TUnidadeTranspLacUnidTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TUnidadeTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpUnidTransp")]
    public required TtipoUnidTransp TpUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idUnidTransp")]
    public required TContainer IDUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe lacUnidTransp,omitempty")]
    public required TUnidadeTranspLacUnidTransp[] LacUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty")]
    public TDec03020303? QtdRat { get; init; }
}
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerMDe(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TtipoUnidCarga(string Value);
public readonly record struct TtipoUnidTransp(string Value);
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
public readonly record struct DateTime(string Value);
public readonly record struct Integer(string Value);
public readonly record struct String(string Value);
public sealed class AquavContentInfTermCarreg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cTermCarreg")]
    public required string CTermCarreg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xTermCarreg")]
    public required string XTermCarreg { get; init; }
}
public sealed class AquavContentInfTermDescarreg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cTermDescarreg")]
    public required string CTermDescarreg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xTermDescarreg")]
    public required string XTermDescarreg { get; init; }
}
public sealed class AquavContentInfEmbComb {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cEmbComb")]
    public required string CEmbComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xBalsa")]
    public required string XBalsa { get; init; }
}
public sealed class AquavContentInfUnidCargaVazia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idUnidCargaVazia")]
    public required TContainer IDUnidCargaVazia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpUnidCargaVazia")]
    public required string TpUnidCargaVazia { get; init; }
}
public sealed class AquavContentInfUnidTranspVazia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idUnidTranspVazia")]
    public required TContainer IDUnidTranspVazia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpUnidTranspVazia")]
    public required string TpUnidTranspVazia { get; init; }
}
public sealed class AquavContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe irin")]
    public required string Irin { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpEmb")]
    public required string TpEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cEmbar")]
    public required string CEmbar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xEmbar")]
    public required string XEmbar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nViag")]
    public required string NViag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cPrtEmb")]
    public required string CPrtEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cPrtDest")]
    public required string CPrtDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe prtTrans,omitempty")]
    public string? PrtTrans { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpNav,omitempty")]
    public string? TpNav { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infTermCarreg,omitempty")]
    public required AquavContentInfTermCarreg[] InfTermCarreg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infTermDescarreg,omitempty")]
    public required AquavContentInfTermDescarreg[] InfTermDescarreg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infEmbComb,omitempty")]
    public required AquavContentInfEmbComb[] InfEmbComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidCargaVazia,omitempty")]
    public required AquavContentInfUnidCargaVazia[] InfUnidCargaVazia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infUnidTranspVazia,omitempty")]
    public required AquavContentInfUnidTranspVazia[] InfUnidTranspVazia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe MMSI,omitempty")]
    public string? MMSI { get; init; }
}
public sealed class Aquav {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe aquav")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required AquavContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
