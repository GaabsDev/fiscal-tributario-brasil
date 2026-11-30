namespace FiscalTributarioBrasil;

/// <summary>Representa um documento fiscal gerado a partir do Fiscal IR auditado.</summary>
public sealed class FiscalDocument
{
    /// <summary>Informações da Nota Fiscal eletrônica</summary>
    public string InfNFe { get; init; } = string.Empty;
    /// <summary>Campo definido pelo leiaute fiscal oficial.</summary>
    public Dictionary<string, object?> Signature { get; init; } = new();
    /// <summary>Informações suplementares Nota Fiscal</summary>
    public string? InfNFeSupl { get; init; }

    /// <summary>Valida os campos obrigatórios representáveis pelo SDK.</summary>
    /// <returns>Lista imutável de mensagens de validação.</returns>
    public IReadOnlyList<string> Validate()
    {
        var errors = new List<string>();
        if (InfNFe is null or "") errors.Add("infNFe is required");
        if (Signature is null) errors.Add("Signature is required");
        return errors;
    }
}
