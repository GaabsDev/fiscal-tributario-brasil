#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_dere_producao__enviolotedere_v1_0_1;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TEventoDere {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required ID ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public readonly record struct ID(string Value);
public readonly record struct String(string Value);
public sealed class DeREContentLoteEventosIdeContrib {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 nrInsc")]
    public required string NrInsc { get; init; }
}
public sealed class DeREContentLoteEventosEventos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 evento,omitempty")]
    public required TEventoDere[] Evento { get; init; }
}
public sealed class DeREContentLoteEventos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 ideContrib")]
    public required DeREContentLoteEventosIdeContrib IdeContrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 eventos")]
    public required DeREContentLoteEventosEventos Eventos { get; init; }
}
public sealed class DeREContent {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 loteEventos")]
    public required DeREContentLoteEventos LoteEventos { get; init; }
}
public sealed class DeRE {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 DeRE")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DeREContent Content { get; init; }
}
