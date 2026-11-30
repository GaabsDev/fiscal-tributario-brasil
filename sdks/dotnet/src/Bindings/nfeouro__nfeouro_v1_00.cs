#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfeouro__nfeouro_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TCCompradorOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro tpComp")]
    public required TSTipoCompOuro TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty")]
    public TCIDCPFCompVend? IDCPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty")]
    public TSNIF? NIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty")]
    public TSNomeFantasia? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro end")]
    public required TCEnderecoVendedor End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCDAO {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeOuro Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro infDAO")]
    public required TCInfDAO InfDAO { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TCDetInfoOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro tpOuro")]
    public required TSTipologiaOuro TpOuro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro teorOuro")]
    public required TSDec2V2 TeorOuro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro metodo")]
    public required TSMetodoPurezaOuro Metodo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro qtdOuroBruto")]
    public required TSDec15V2 QtdOuroBruto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cNCM")]
    public required TSNomComumMercosul CNCM { get; init; }
}
public sealed class TCDetOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro vUnGrOuro")]
    public required TSDec15V2 VUnGrOuro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro infOuro,omitempty")]
    public required TCDetInfoOuro[] InfOuro { get; init; }
}
public sealed class TCEmitenteDAO {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ")]
    public required TSCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro IM")]
    public required TSInscMun IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty")]
    public TSNomeFantasia? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro end,omitempty")]
    public TCEnderecoEmit? End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCEndExterior {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cPais")]
    public required TSCodPaisISO CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cEndPost")]
    public required TSCodigoEndPostal CEndPost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xCidade")]
    public required TSCidade XCidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xEstProvReg")]
    public required TSEstadoProvRegiao XEstProvReg { get; init; }
}
public sealed class TCEndNacional {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CEP")]
    public required TSCEP CEP { get; init; }
}
public sealed class TCEnderecoEmit {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CEP")]
    public required TSCEP CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xBairro")]
    public required TSBairro XBairro { get; init; }
}
public sealed class TCEnderecoPostoAtend {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CEP,omitempty")]
    public TSCEP? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xBairro")]
    public required TSBairro XBairro { get; init; }
}
public sealed class TCEnderecoVendedor {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro endNac,omitempty")]
    public TCEndNacional? EndNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro endExt,omitempty")]
    public TCEndExterior? EndExt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xBairro")]
    public required TSBairro XBairro { get; init; }
}
public sealed class TCIDCNPJVendedor {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ")]
    public required TSCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cpfRepPJ")]
    public required TSCPF CPFRepPJ { get; init; }
}
public sealed class TCIDCPFCompVend {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CPF")]
    public required TSCPF CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nDI")]
    public required TSNumDocIdent NDI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro orgExp")]
    public required TSDesc60 OrgExp { get; init; }
}
public sealed class TCIDTranspOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome")]
    public required TSNomeFantasia XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMunOr")]
    public required TSCodMunIBGE CMunOr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMunDest")]
    public required TSCodMunIBGE CMunDest { get; init; }
}
public sealed class TCInfAquisOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nTitLavra")]
    public required TSNumTitLavra NTitLavra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nProcPermLavra")]
    public required TSNumProcPermLavra NProcPermLavra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro areaLavra")]
    public required TSDesc255 AreaLavra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro faseProcPerm")]
    public required TSTipoFaseProcPerm FaseProcPerm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro sitPLG")]
    public required TSTipoSituacoPLG SitPLG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro dtVencPLG")]
    public required TSData DtVencPLG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nLicAmb")]
    public required TSNumLicAmbiental NLicAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro orgLicAmb")]
    public required TSDesc255 OrgLicAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nGuia,omitempty")]
    public TSNumGuia? NGuia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro dEmisGuia,omitempty")]
    public TSData? DEmisGuia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro dFimTrans,omitempty")]
    public TSData? DFimTrans { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro localAq")]
    public required TCInfLocalAquis LocalAq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro pgtoOp,omitempty")]
    public TCInfPgtoAquis? PgtoOp { get; init; }
}
public sealed class TCInfComercioExtOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nEdmov")]
    public required TSNumEDmov NEdmov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMun,omitempty")]
    public TSCodMunIBGE? CMun { get; init; }
}
public sealed class TCInfDAO {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required TSIDDAO ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro dhEmi")]
    public required TSDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro verAplic")]
    public required TSVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro serieDAO")]
    public required TSSerieDAO SerieDAO { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nDAO")]
    public required TSNumDAO NDAO { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro opDAO")]
    public required TSTipoOperDAO OpDAO { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro tpOp")]
    public required TSTipoPapelEmitente TpOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro dCompet")]
    public required TSData DCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMunEmi")]
    public required TSCodMunIBGE CMunEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro subst,omitempty")]
    public TCSubstituicao? Subst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro emit")]
    public required TCEmitenteDAO Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro vendedor,omitempty")]
    public TCVendedorOuro? Vendedor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro comprador,omitempty")]
    public TCCompradorOuro? Comprador { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro transp,omitempty")]
    public TCTranspOuro? Transp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro infOp")]
    public required TCInfOperOuro InfOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro notasRef,omitempty")]
    public TCNotasReferenc? NotasRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro ouro")]
    public required TCDetOuro Ouro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xInfComp,omitempty")]
    public TSDesc255? XInfComp { get; init; }
}
public sealed class TCInfLocalAquis {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CPF")]
    public required TSCPF CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nUnicad,omitempty")]
    public TSNumDoisDigitos? NUnicad { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome")]
    public required TSNomeFantasia XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro end")]
    public required TCEnderecoPostoAtend End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCInfNFeOuro {
}
public sealed class TCInfNegocOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro natOp")]
    public required TSTipoNatNegocOuro NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro custodCNPJ,omitempty")]
    public TSCNPJ? CustodCNPJ { get; init; }
}
public sealed class TCInfOperOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro aquis,omitempty")]
    public TCInfAquisOuro? Aquis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro regmin,omitempty")]
    public TCRegAprMineral? Regmin { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro remes,omitempty")]
    public TCInfRemessaOuro? Remes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro negoc,omitempty")]
    public TCInfNegocOuro? Negoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro comex,omitempty")]
    public TCInfComercioExtOuro? Comex { get; init; }
}
public sealed class TCInfPgtoAquis {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nBanco")]
    public required TSNumBanco NBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nAgencia")]
    public required TSNumAgencia NAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nConta")]
    public required TSNumConta NConta { get; init; }
}
public sealed class TCInfRemessaOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro natRem")]
    public required TSTipoNatRemessa NatRem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty")]
    public TSNomeFantasia? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro end,omitempty")]
    public TCEnderecoEmit? End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCNFeOuro {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFeOuro Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro infNFeOuro")]
    public required TCInfNFeOuro InfNFeOuro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCNotasReferenc {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro chaveAcesso,omitempty")]
    public required TSChaveNFeOuro[] ChaveAcesso { get; init; }
}
public sealed class TCRegAprMineral {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xInfo")]
    public required TSDescPrimVendaOuro XInfo { get; init; }
}
public sealed class TCSubstituicao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro chSubstda")]
    public required TSChaveNFeOuro ChSubstda { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro cMotivo")]
    public required TSCodMotivSubst CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xMotivo,omitempty")]
    public TSMotivo? XMotivo { get; init; }
}
public sealed class TCTranspOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro idTransp,omitempty")]
    public required TCIDTranspOuro[] IDTransp { get; init; }
}
public sealed class TCVendedorOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro tpVend")]
    public required TSTipoVendOuro TpVend { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro idCNPJ,omitempty")]
    public TCIDCNPJVendedor? IDCNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty")]
    public TCIDCPFCompVend? IDCPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty")]
    public TSNIF? NIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty")]
    public TSNomeFantasia? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro nRegVend,omitempty")]
    public TSNumRegComercVend? NRegVend { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro end")]
    public required TCEnderecoVendedor End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro email,omitempty")]
    public TSEmail? Email { get; init; }
}
public readonly record struct TSBairro(string Value);
public readonly record struct TSCEP(string Value);
public readonly record struct TSCNPJ(string Value);
public readonly record struct TSCPF(string Value);
public readonly record struct TSChaveNFeOuro(string Value);
public readonly record struct TSCidade(string Value);
public readonly record struct TSCodMotivSubst(string Value);
public readonly record struct TSCodMunIBGE(string Value);
public readonly record struct TSCodPaisISO(string Value);
public readonly record struct TSCodigoEndPostal(string Value);
public readonly record struct TSComplementoEndereco(string Value);
public readonly record struct TSData(string Value);
public readonly record struct TSDateTimeUTC(string Value);
public readonly record struct TSDec15V2(string Value);
public readonly record struct TSDec1V2(string Value);
public readonly record struct TSDec2V2(string Value);
public readonly record struct TSDesc255(string Value);
public readonly record struct TSDesc60(string Value);
public readonly record struct TSDescPrimVendaOuro(string Value);
public readonly record struct TSEmail(string Value);
public readonly record struct TSEstadoProvRegiao(string Value);
public readonly record struct TSIDDAO(string Value);
public readonly record struct TSInscMun(string Value);
public readonly record struct TSLogradouro(string Value);
public readonly record struct TSMetodoPurezaOuro(string Value);
public readonly record struct TSMotivo(string Value);
public readonly record struct TSNIF(string Value);
public readonly record struct TSNomComumMercosul(string Value);
public readonly record struct TSNomeFantasia(string Value);
public readonly record struct TSNumAgencia(string Value);
public readonly record struct TSNumBanco(string Value);
public readonly record struct TSNumConta(string Value);
public readonly record struct TSNumDAO(string Value);
public readonly record struct TSNumDocIdent(string Value);
public readonly record struct TSNumDoisDigitos(string Value);
public readonly record struct TSNumEDmov(string Value);
public readonly record struct TSNumGuia(string Value);
public readonly record struct TSNumLicAmbiental(string Value);
public readonly record struct TSNumProcPermLavra(string Value);
public readonly record struct TSNumRegComercVend(string Value);
public readonly record struct TSNumTitLavra(string Value);
public readonly record struct TSNumeroEndereco(string Value);
public readonly record struct TSSerieDAO(string Value);
public readonly record struct TSString(string Value);
public readonly record struct TSStringComQuebraDeLinha(string Value);
public readonly record struct TSTelefone(string Value);
public readonly record struct TSTipoAmbiente(string Value);
public readonly record struct TSTipoCompOuro(string Value);
public readonly record struct TSTipoFaseProcPerm(string Value);
public readonly record struct TSTipoInscFederal(string Value);
public readonly record struct TSTipoNatNegocOuro(string Value);
public readonly record struct TSTipoNatRemessa(string Value);
public readonly record struct TSTipoOperDAO(string Value);
public readonly record struct TSTipoPapelEmitente(string Value);
public readonly record struct TSTipoSituacoPLG(string Value);
public readonly record struct TSTipoVendOuro(string Value);
public readonly record struct TSTipologiaOuro(string Value);
public readonly record struct TSVerAplic(string Value);
public readonly record struct TVerNFeOuro(string Value);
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
public sealed class NFeOuro {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfeouro NFeOuro")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TCNFeOuro Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
