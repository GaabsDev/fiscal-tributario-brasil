using System.Diagnostics;

namespace FiscalTributarioBrasil;

public static class SchemaValidation
{
    /// <summary>Validates an XML file against a trusted entry XSD.</summary>
    public static async Task ValidateXmlAsync(string schemaPath, string xmlPath, CancellationToken cancellationToken = default)
    {
        var info = new ProcessStartInfo("xmllint") { UseShellExecute = false, RedirectStandardError = true };
        foreach (var argument in new[] { "--nonet", "--noout", "--schema", Path.GetFullPath(schemaPath), Path.GetFullPath(xmlPath) })
            info.ArgumentList.Add(argument);
        using var process = Process.Start(info) ?? throw new InvalidOperationException("Could not start xmllint.");
        try
        {
            var diagnostic = process.StandardError.ReadToEndAsync(cancellationToken);
            await process.WaitForExitAsync(cancellationToken);
            var error = await diagnostic;
            if (process.ExitCode != 0)
                throw new InvalidDataException(error);
        }
        catch (OperationCanceledException)
        {
            if (!process.HasExited) process.Kill();
            throw;
        }
    }
}
