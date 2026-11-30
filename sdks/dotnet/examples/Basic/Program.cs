using System.Text;
using System.Text.Json;
using FiscalTributarioBrasil;

if (args.Length == 0)
{
    var document = new FiscalDocument();
    Console.WriteLine($"Validation errors: {document.Validate().Count}");
    return;
}

using var checks = JsonDocument.Parse(File.ReadAllBytes(args[0]));
using var catalog = JsonDocument.Parse(File.ReadAllBytes(args[1]));
var active = catalog.RootElement.GetProperty("rules");
foreach (var check in checks.RootElement.EnumerateArray())
{
    var actual = FiscalRules.ValidateNFe(Encoding.UTF8.GetBytes(check.GetProperty("xml").GetString()!));
    var expected = check.GetProperty("expected").EnumerateArray()
        .Where(issue => active.TryGetProperty(issue.GetProperty("rule_id").GetString()!, out _)).ToArray();
    if (actual.Count != expected.Length || !actual.Zip(expected).All(pair =>
        pair.First.Count == pair.Second.EnumerateObject().Count() &&
        pair.Second.EnumerateObject().All(field => pair.First.TryGetValue(field.Name, out var value) && value == field.Value.GetString())))
        throw new InvalidDataException($"Fiscal parity failed: {check.GetProperty("name").GetString()}");
}
