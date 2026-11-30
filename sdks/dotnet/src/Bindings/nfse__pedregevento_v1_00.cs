#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfse__pedregevento_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TCAtvEvento {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse desc")]
    public required TSDesc255 Desc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dtIni")]
    public required Date DtIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dtFim")]
    public required Date DtFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse id,omitempty")]
    public TSIdeEvento? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse end,omitempty")]
    public TCEnderecoSimples? End { get; init; }
}
public sealed class TCBeneficioMunicipal {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpBM")]
    public required TSOpTipoBM TpBM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nBM")]
    public required TSNumBeneficioMunicipal NBM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vRedBCBM,omitempty")]
    public TSDec15V2? VRedBCBM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pRedBCBM,omitempty")]
    public TSDec3V2? PRedBCBM { get; init; }
}
public sealed class TCCServ {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cTribNac")]
    public required TSCodTribNac CTribNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cTribMun,omitempty")]
    public TCCodTribMun? CTribMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDescServ")]
    public required TSDesc2000 XDescServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cNBS,omitempty")]
    public TSCodNBS? CNBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cIntContrib,omitempty")]
    public TSCodigoInternoContribuinte? CIntContrib { get; init; }
}
public readonly record struct TCCodTribMun(string Value);
public sealed class TCComExterior {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse mdPrestacao")]
    public required TSModoPrestacao MdPrestacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vincPrest")]
    public required TSVincPrest VincPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpMoeda")]
    public required TSCodMoeda TpMoeda { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vServMoeda")]
    public required TSDec15V2 VServMoeda { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse mecAFComexP")]
    public required TSMecAFComExPrest MecAFComexP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse mecAFComexT")]
    public required TSMecAFComExToma MecAFComexT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse movTempBens")]
    public required TSMovTempBens MovTempBens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDI,omitempty")]
    public TSNumDocImport? NDI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nRE,omitempty")]
    public TSNumRegExport? NRE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse mdic")]
    public required TSEnvMDIC Mdic { get; init; }
}
public sealed class TCDPS {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFSe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infDPS")]
    public required TCInfDPS InfDPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TCDocDedRed {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse chNFSe,omitempty")]
    public TSChaveNFSe? ChNFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse chNFe,omitempty")]
    public TSChaveNFe? ChNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse NFSeMun,omitempty")]
    public TCDocOutNFSe? NFSeMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse NFNFS,omitempty")]
    public TCDocNFNFS? NFNFS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDocFisc,omitempty")]
    public TSDesc255? NDocFisc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDoc,omitempty")]
    public TSDesc255? NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpDedRed")]
    public required TSIdeDedRed TpDedRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDescOutDed,omitempty")]
    public TSDescOutDedRed? XDescOutDed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dtEmiDoc")]
    public required Date DtEmiDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDedutivelRedutivel")]
    public required TSDec15V2 VDedutivelRedutivel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDeducaoReducao")]
    public required TSDec15V2 VDeducaoReducao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse fornec,omitempty")]
    public TCInfoPessoa? Fornec { get; init; }
}
public sealed class TCDocNFNFS {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nNFS")]
    public required TSNum7Dig NNFS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse modNFS")]
    public required TSNum15Dig ModNFS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse serieNFS")]
    public required TSSerieNFNFS SerieNFS { get; init; }
}
public sealed class TCDocOutNFSe {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMunNFSeMun")]
    public required TSCodMunIBGE CMunNFSeMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nNFSeMun")]
    public required TSNum15Dig NNFSeMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cVerifNFSeMun")]
    public required TSCodVerificacao CVerifNFSeMun { get; init; }
}
public sealed class TCEmitente {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse IM,omitempty")]
    public TSInscMun? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xNome")]
    public required TSNomeRazaoSocial XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xFant,omitempty")]
    public TSNomeFantasia? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse enderNac")]
    public required TCEnderecoEmitente EnderNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCEnderExt {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cPais")]
    public required TSCodPaisISO CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cEndPost")]
    public required TSCodigoEndPostal CEndPost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCidade")]
    public required TSCidade XCidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xEstProvReg")]
    public required TSEstadoProvRegiao XEstProvReg { get; init; }
}
public sealed class TCEnderExtSimples {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cEndPost")]
    public required TSCodigoEndPostal CEndPost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCidade")]
    public required TSCidade XCidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xEstProvReg")]
    public required TSEstadoProvRegiao XEstProvReg { get; init; }
}
public sealed class TCEnderNac {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CEP")]
    public required TSCEP CEP { get; init; }
}
public sealed class TCEnderObraEvento {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cEndPost")]
    public required TSCodigoEndPostal CEndPost { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xBairro")]
    public required TSBairro XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCidade")]
    public required TSCidade XCidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xEstProvReg")]
    public required TSEstadoProvRegiao XEstProvReg { get; init; }
}
public sealed class TCEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse endNac,omitempty")]
    public TCEnderNac? EndNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse endExt,omitempty")]
    public TCEnderExt? EndExt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xBairro")]
    public required TSBairro XBairro { get; init; }
}
public sealed class TCEnderecoEmitente {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xBairro")]
    public required TSBairro XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMun")]
    public required TSCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse UF")]
    public required TSUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CEP")]
    public required TSCEP CEP { get; init; }
}
public sealed class TCEnderecoSimples {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CEP,omitempty")]
    public TSCEP? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse endExt,omitempty")]
    public TCEnderExtSimples? EndExt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLgr")]
    public required TSLogradouro XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nro")]
    public required TSNumeroEndereco Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xCpl,omitempty")]
    public TSComplementoEndereco? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xBairro")]
    public required TSBairro XBairro { get; init; }
}
public sealed class TCEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFSe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infEvento")]
    public required TCInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCExigSuspensa {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpSusp")]
    public required TSOpExigSuspensa TpSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nProcesso")]
    public required TSNumProcExigSuspensa NProcesso { get; init; }
}
public sealed class TCExploracaoRodoviaria {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse categVeic")]
    public required TSCategVeic CategVeic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nEixos")]
    public required TSNumEixos NEixos { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse rodagem")]
    public required TSRodagem Rodagem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse sentido")]
    public required TSSentido Sentido { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse placa")]
    public required TSPlaca Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse codAcessoPed")]
    public required TSCodAcessoPed CodAcessoPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse codContrato")]
    public required TSCodContrato CodContrato { get; init; }
}
public sealed class TCInfDPS {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required TSIDDPS ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dhEmi")]
    public required TSDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse verAplic")]
    public required TSVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse serie")]
    public required TSSerieDPS Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDPS")]
    public required TSNumDPS NDPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dCompet")]
    public required TSData DCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpEmit")]
    public required TSEmitenteDPS TpEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cLocEmi")]
    public required TSCodMunIBGE CLocEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse subst,omitempty")]
    public TCSubstituicao? Subst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse prest")]
    public required TCInfoPrestador Prest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse toma,omitempty")]
    public TCInfoPessoa? Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse interm,omitempty")]
    public TCInfoPessoa? Interm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse serv")]
    public required TCServ Serv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse valores")]
    public required TCInfoValores Valores { get; init; }
}
public sealed class TCInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required TSIDEvento ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse verAplic,omitempty")]
    public TSVerAplic? VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse ambGer")]
    public required TSAmbGeradorEvt AmbGer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nSeqEvento")]
    public required TSNum3Dig NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dhProc")]
    public required TSDateTimeUTC DhProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDFSe")]
    public required TSNumDFe NDFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pedRegEvento")]
    public required TCPedRegEvt PedRegEvento { get; init; }
}
public sealed class TCInfNFSe {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required TSIDNFSe ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLocEmi")]
    public required TSDesc150 XLocEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLocPrestacao")]
    public required TSDesc150 XLocPrestacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nNFSe")]
    public required TSNNFSe NNFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cLocIncid,omitempty")]
    public TSCodMunIBGE? CLocIncid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xLocIncid,omitempty")]
    public TSDesc150? XLocIncid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xTribNac")]
    public required TSDesc600 XTribNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xTribMun,omitempty")]
    public TSDesc600? XTribMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xNBS,omitempty")]
    public TSDesc600? XNBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse verAplic")]
    public required TSVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse ambGer")]
    public required TSAmbGeradorNFSe AmbGer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpEmis")]
    public required TSTipoEmissao TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse procEmi,omitempty")]
    public TSProcEmissao? ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dhProc")]
    public required TSDateTimeUTC DhProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nDFSe")]
    public required TSNDFSe NDFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse emit")]
    public required TCEmitente Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse valores")]
    public required TCValoresNFSe Valores { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse DPS")]
    public required TCDPS DPS { get; init; }
}
public sealed class TCInfPedReg {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required TSIDPedRefEvt ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpAmb")]
    public required TSTipoAmbiente TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse verAplic")]
    public required TSVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse dhEvento")]
    public required TSDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CNPJAutor,omitempty")]
    public TSCNPJ? CNPJAutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAutor,omitempty")]
    public TSCPF? CPFAutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse chNFSe")]
    public required TSChaveNFSe ChNFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e101101,omitempty")]
    public TE101101? E101101 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e105102,omitempty")]
    public TE105102? E105102 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e101103,omitempty")]
    public TE101103? E101103 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e105104,omitempty")]
    public TE105104? E105104 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e105105,omitempty")]
    public TE105105? E105105 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e202201,omitempty")]
    public TE202201? E202201 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e203202,omitempty")]
    public TE203202? E203202 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e204203,omitempty")]
    public TE204203? E204203 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e205204,omitempty")]
    public TE205204? E205204 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e202205,omitempty")]
    public TE202205? E202205 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e203206,omitempty")]
    public TE203206? E203206 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e204207,omitempty")]
    public TE204207? E204207 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e205208,omitempty")]
    public TE205208? E205208 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e305101,omitempty")]
    public TE305101? E305101 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e305102,omitempty")]
    public TE305102? E305102 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse e305103,omitempty")]
    public TE305103? E305103 { get; init; }
}
public sealed class TCInfoCompl {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse idDocTec,omitempty")]
    public TSDRT? IDDocTec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse docRef,omitempty")]
    public TSDesc255? DocRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty")]
    public TSDescInfCompl? XInfComp { get; init; }
}
public sealed class TCInfoDedRed {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pDR,omitempty")]
    public TSDec3V2? PDR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDR,omitempty")]
    public TSDec15V2? VDR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse documentos,omitempty")]
    public TCListaDocDedRed? Documentos { get; init; }
}
public sealed class TCInfoEventoAnulacaoRejeicao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse idEvManifRej")]
    public required TSIDNumEvento IDEvManifRej { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TCInfoEventoRejeicao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodMotivoRejeicao CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty")]
    public TSMotivo? XMotivo { get; init; }
}
public sealed class TCInfoObra {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cObra,omitempty")]
    public TSCodObra? CObra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty")]
    public TSInscImobFisc? InscImobFisc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse end,omitempty")]
    public TCEnderecoSimples? End { get; init; }
}
public sealed class TCInfoPessoa {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse NIF,omitempty")]
    public TSNIF? NIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty")]
    public TSCodNaoNIF? CNaoNIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty")]
    public TSCAEPF? CAEPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse IM,omitempty")]
    public TSInscMun? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xNome")]
    public required TSNomeRazaoSocial XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse end,omitempty")]
    public TCEndereco? End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse email,omitempty")]
    public TSEmail? Email { get; init; }
}
public sealed class TCInfoPrestador {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty")]
    public TSCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPF,omitempty")]
    public TSCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse NIF,omitempty")]
    public TSNIF? NIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty")]
    public TSCodNaoNIF? CNaoNIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty")]
    public TSCAEPF? CAEPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse IM,omitempty")]
    public TSInscMun? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xNome,omitempty")]
    public TSNomeRazaoSocial? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse end,omitempty")]
    public TCEndereco? End { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse fone,omitempty")]
    public TSTelefone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse email,omitempty")]
    public TSEmail? Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse regTrib")]
    public required TCRegTrib RegTrib { get; init; }
}
public sealed class TCInfoTributacao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tribMun")]
    public required TCTribMunicipal TribMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tribFed,omitempty")]
    public TCTribFederal? TribFed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse totTrib")]
    public required TCTribTotal TotTrib { get; init; }
}
public sealed class TCInfoValores {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vServPrest")]
    public required TCVServPrest VServPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDescCondIncond,omitempty")]
    public TCVDescCondIncond? VDescCondIncond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDedRed,omitempty")]
    public TCInfoDedRed? VDedRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse trib")]
    public required TCInfoTributacao Trib { get; init; }
}
public sealed class TCListaDocDedRed {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse docDedRed,omitempty")]
    public required TCDocDedRed[] DocDedRed { get; init; }
}
public sealed class TCListaEventos {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse codEvento,omitempty")]
    public required TSCodigoEventoNFSe[] CodEvento { get; init; }
}
public sealed class TCLocPrest {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty")]
    public TSCodMunIBGE? CLocPrestacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty")]
    public TSCodPaisISO? CPaisPrestacao { get; init; }
}
public sealed class TCLocacaoSublocacao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse categ")]
    public required TSCategoriaServico Categ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse objeto")]
    public required TCObjetoLocacao Objeto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse extensao")]
    public required TSExtensaoTotal Extensao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nPostes")]
    public required TSNumeroPostes NPostes { get; init; }
}
public sealed class TCNFSe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFSe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infNFSe")]
    public required TCInfNFSe InfNFSe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TCObjetoLocacao(string Value);
public sealed class TCPedRegEvt {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFSe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infPedReg")]
    public required TCInfPedReg InfPedReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TCRegTrib {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse opSimpNac")]
    public required TSOpSimpNac OpSimpNac { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty")]
    public TSRegimeApuracaoSimpNac? RegApTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse regEspTrib")]
    public required TSRegEspTrib RegEspTrib { get; init; }
}
public sealed class TCServ {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse locPrest")]
    public required TCLocPrest LocPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cServ")]
    public required TCCServ CServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse comExt,omitempty")]
    public TCComExterior? ComExt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse lsadppu,omitempty")]
    public TCLocacaoSublocacao? Lsadppu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse obra,omitempty")]
    public TCInfoObra? Obra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty")]
    public TCAtvEvento? AtvEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse explRod,omitempty")]
    public TCExploracaoRodoviaria? ExplRod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infoCompl,omitempty")]
    public TCInfoCompl? InfoCompl { get; init; }
}
public sealed class TCSubstituicao {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse chSubstda")]
    public required TSChaveNFSe ChSubstda { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustSubst CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty")]
    public TSMotivo? XMotivo { get; init; }
}
public sealed class TCTribFederal {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse piscofins,omitempty")]
    public TCTribOutrosPISCOFINS? Piscofins { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vRetCP,omitempty")]
    public TSDec15V2? VRetCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vRetIRRF,omitempty")]
    public TSDec15V2? VRetIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vRetCSLL,omitempty")]
    public TSDec15V2? VRetCSLL { get; init; }
}
public sealed class TCTribMunicipal {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tribISSQN")]
    public required TSTribISSQN TribISSQN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cPaisResult,omitempty")]
    public TSCodPaisISO? CPaisResult { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse BM,omitempty")]
    public TCBeneficioMunicipal? BM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty")]
    public TCExigSuspensa? ExigSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty")]
    public TSTipoImunidadeISSQN? TpImunidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pAliq,omitempty")]
    public TSDec1V2? PAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpRetISSQN")]
    public required TSTipoRetISSQN TpRetISSQN { get; init; }
}
public sealed class TCTribOutrosPISCOFINS {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CST")]
    public required TSTipoCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vBCPisCofins,omitempty")]
    public TSDec15V2? VBCPISCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pAliqPis,omitempty")]
    public TSDec2V2? PAliqPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pAliqCofins,omitempty")]
    public TSDec2V2? PAliqCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vPis,omitempty")]
    public TSDec15V2? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vCofins,omitempty")]
    public TSDec15V2? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpRetPisCofins,omitempty")]
    public TSTipoRetPISCOFINS? TpRetPISCOFINS { get; init; }
}
public sealed class TCTribTotal {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vTotTrib,omitempty")]
    public TCTribTotalMonet? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pTotTrib,omitempty")]
    public TCTribTotalPercent? PTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse indTotTrib,omitempty")]
    public TSTipoIndTotTrib? IndTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pTotTribSN,omitempty")]
    public TSDec2V2? PTotTribSN { get; init; }
}
public sealed class TCTribTotalMonet {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vTotTribFed")]
    public required TSDec15V2 VTotTribFed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vTotTribEst")]
    public required TSDec15V2 VTotTribEst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vTotTribMun")]
    public required TSDec15V2 VTotTribMun { get; init; }
}
public sealed class TCTribTotalPercent {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pTotTribFed")]
    public required TSDec3V2 PTotTribFed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pTotTribEst")]
    public required TSDec3V2 PTotTribEst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pTotTribMun")]
    public required TSDec3V2 PTotTribMun { get; init; }
}
public sealed class TCVDescCondIncond {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDescIncond,omitempty")]
    public TSDec15V2? VDescIncond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vDescCond,omitempty")]
    public TSDec15V2? VDescCond { get; init; }
}
public sealed class TCVServPrest {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vReceb,omitempty")]
    public TSDec15V2? VReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vServ")]
    public required TSDec15V2 VServ { get; init; }
}
public sealed class TCValoresNFSe {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vCalcDR,omitempty")]
    public TSDec15V2? VCalcDR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse tpBM,omitempty")]
    public TSDesc40? TpBM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty")]
    public TSDec15V2? VCalcBM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vBC,omitempty")]
    public TSDec15V2? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty")]
    public TSDec1V2? PAliqAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty")]
    public TSDec15V2? VISSQN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty")]
    public TSDec15V2? VTotalRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse vLiq")]
    public required TSDec15V2 VLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty")]
    public TSDesc2000? XOutInf { get; init; }
}
public sealed class TE101101 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustCanc CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TE101103 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustAnaliseFiscalCanc CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TE105102 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustSubst CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty")]
    public TSMotivo? XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse chSubstituta")]
    public required TSChaveNFSe ChSubstituta { get; init; }
}
public sealed class TE105104 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty")]
    public TSNumProcAdmAnaliseFiscalCanc? NProcAdm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustAnaliseFiscalCancDef CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TE105105 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty")]
    public TSNumProcAdmAnaliseFiscalCanc? NProcAdm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse cMotivo")]
    public required TSCodJustAnaliseFiscalCancIndef CMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
}
public sealed class TE202201 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
}
public sealed class TE202205 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infRej")]
    public required TCInfoEventoRejeicao InfRej { get; init; }
}
public sealed class TE203202 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
}
public sealed class TE203206 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infRej")]
    public required TCInfoEventoRejeicao InfRej { get; init; }
}
public sealed class TE204203 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
}
public sealed class TE204207 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infRej")]
    public required TCInfoEventoRejeicao InfRej { get; init; }
}
public sealed class TE205204 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
}
public sealed class TE205208 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse infAnRej")]
    public required TCInfoEventoAnulacaoRejeicao InfAnRej { get; init; }
}
public sealed class TE305101 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse nProcAdm")]
    public required TSNumProcAdmAnaliseFiscalCanc NProcAdm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xProcAdm")]
    public required TSMotivo XProcAdm { get; init; }
}
public sealed class TE305102 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xMotivo")]
    public required TSMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse codEvento")]
    public required TSCodigoEventoNFSe CodEvento { get; init; }
}
public sealed class TE305103 {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse xDesc")]
    public required string XDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse CPFAgTrib")]
    public required TSCPF CPFAgTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse idBloqOfic")]
    public required TSIDNumEvento IDBloqOfic { get; init; }
}
public readonly record struct TSAmbGeradorEvt(string Value);
public readonly record struct TSAmbGeradorNFSe(string Value);
public readonly record struct TSBairro(string Value);
public readonly record struct TSCAEPF(string Value);
public readonly record struct TSCEP(string Value);
public readonly record struct TSCNPJ(string Value);
public readonly record struct TSCPF(string Value);
public readonly record struct TSCategVeic(string Value);
public readonly record struct TSCategoriaServico(string Value);
public readonly record struct TSChaveNFSe(string Value);
public readonly record struct TSChaveNFe(string Value);
public readonly record struct TSCidade(string Value);
public readonly record struct TSCodAcessoPed(string Value);
public readonly record struct TSCodAutorManifestacao(string Value);
public readonly record struct TSCodContrato(string Value);
public readonly record struct TSCodJustAnaliseFiscalCanc(string Value);
public readonly record struct TSCodJustAnaliseFiscalCancDef(string Value);
public readonly record struct TSCodJustAnaliseFiscalCancIndef(string Value);
public readonly record struct TSCodJustCanc(string Value);
public readonly record struct TSCodJustSubst(string Value);
public readonly record struct TSCodMoeda(string Value);
public readonly record struct TSCodMotivoRejeicao(string Value);
public readonly record struct TSCodMunIBGE(string Value);
public readonly record struct TSCodNBS(string Value);
public readonly record struct TSCodNaoNIF(string Value);
public readonly record struct TSCodObra(string Value);
public readonly record struct TSCodPaisISO(string Value);
public readonly record struct TSCodTribNac(string Value);
public readonly record struct TSCodVerificacao(string Value);
public readonly record struct TSCodigoEndPostal(string Value);
public readonly record struct TSCodigoEventoNFSe(string Value);
public readonly record struct TSCodigoInternoContribuinte(string Value);
public readonly record struct TSComplementoEndereco(string Value);
public readonly record struct TSDRT(string Value);
public readonly record struct TSData(string Value);
public readonly record struct TSDataCNC(string Value);
public readonly record struct TSDateTimeUTC(string Value);
public readonly record struct TSDec15V2(string Value);
public readonly record struct TSDec1V2(string Value);
public readonly record struct TSDec2V2(string Value);
public readonly record struct TSDec3V2(string Value);
public readonly record struct TSDesc1000(string Value);
public readonly record struct TSDesc150(string Value);
public readonly record struct TSDesc2000(string Value);
public readonly record struct TSDesc255(string Value);
public readonly record struct TSDesc40(string Value);
public readonly record struct TSDesc600(string Value);
public readonly record struct TSDescInfCompl(string Value);
public readonly record struct TSDescOutDedRed(string Value);
public readonly record struct TSEmail(string Value);
public readonly record struct TSEmitenteDPS(string Value);
public readonly record struct TSEnderCompletoExt(string Value);
public readonly record struct TSEnvMDIC(string Value);
public readonly record struct TSEstadoProvRegiao(string Value);
public readonly record struct TSExtensaoTotal(string Value);
public readonly record struct TSIDCNC(string Value);
public readonly record struct TSIDDPS(string Value);
public readonly record struct TSIDEvento(string Value);
public readonly record struct TSIDNFSe(string Value);
public readonly record struct TSIDNumEvento(string Value);
public readonly record struct TSIDPedRefEvt(string Value);
public readonly record struct TSIdeDedRed(string Value);
public readonly record struct TSIdeEvento(string Value);
public readonly record struct TSInscImobFisc(string Value);
public readonly record struct TSInscMun(string Value);
public readonly record struct TSLogradouro(string Value);
public readonly record struct TSMecAFComExPrest(string Value);
public readonly record struct TSMecAFComExToma(string Value);
public readonly record struct TSModoPrestacao(string Value);
public readonly record struct TSMotivo(string Value);
public readonly record struct TSMotivoSituacaoCadastroContribuinte(string Value);
public readonly record struct TSMovTempBens(string Value);
public readonly record struct TSNDFSe(string Value);
public readonly record struct TSNIF(string Value);
public readonly record struct TSNNFSe(string Value);
public readonly record struct TSNomeFantasia(string Value);
public readonly record struct TSNomeRazaoSocial(string Value);
public readonly record struct TSNum14Dig(string Value);
public readonly record struct TSNum15Dig(string Value);
public readonly record struct TSNum3Dig(string Value);
public readonly record struct TSNum7Dig(string Value);
public readonly record struct TSNumBeneficioMunicipal(string Value);
public readonly record struct TSNumDFe(string Value);
public readonly record struct TSNumDPS(string Value);
public readonly record struct TSNumDocImport(string Value);
public readonly record struct TSNumEixos(string Value);
public readonly record struct TSNumProcAdmAnaliseFiscalCanc(string Value);
public readonly record struct TSNumProcExigSuspensa(string Value);
public readonly record struct TSNumProcesso(string Value);
public readonly record struct TSNumRegExport(string Value);
public readonly record struct TSNumeroEndereco(string Value);
public readonly record struct TSNumeroPostes(string Value);
public readonly record struct TSOpConsumServ(string Value);
public readonly record struct TSOpExigSuspensa(string Value);
public readonly record struct TSOpSNLimUltrap(string Value);
public readonly record struct TSOpSimpNac(string Value);
public readonly record struct TSOpTipoBM(string Value);
public readonly record struct TSPlaca(string Value);
public readonly record struct TSProcEmissao(string Value);
public readonly record struct TSRegEspTrib(string Value);
public readonly record struct TSRegimeApuracaoSimpNac(string Value);
public readonly record struct TSRodagem(string Value);
public readonly record struct TSSentido(string Value);
public readonly record struct TSSerieDPS(string Value);
public readonly record struct TSSerieNFNFS(string Value);
public readonly record struct TSSituacaoCadastroContribuinte(string Value);
public readonly record struct TSSituacaoCadastroContribuinteCNC(string Value);
public readonly record struct TSSituacaoEmissaoNFSe(string Value);
public readonly record struct TSString(string Value);
public readonly record struct TSStringComQuebraDeLinha(string Value);
public readonly record struct TSTelefone(string Value);
public readonly record struct TSTipoAmbiente(string Value);
public readonly record struct TSTipoCST(string Value);
public readonly record struct TSTipoEmissao(string Value);
public readonly record struct TSTipoImunidadeISSQN(string Value);
public readonly record struct TSTipoIndTotTrib(string Value);
public readonly record struct TSTipoRetISSQN(string Value);
public readonly record struct TSTipoRetPISCOFINS(string Value);
public readonly record struct TSTribISSQN(string Value);
public readonly record struct TSUF(string Value);
public readonly record struct TSVerAplic(string Value);
public readonly record struct TSVincPrest(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TVerNFSe(string Value);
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
public readonly record struct Date(string Value);
public readonly record struct String(string Value);
public sealed class PedRegEvento {
    [FiscalTributarioBrasil.XmlField("http://www.sped.fazenda.gov.br/nfse pedRegEvento")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TCPedRegEvt Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
