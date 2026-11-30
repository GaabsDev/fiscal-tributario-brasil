using System.Globalization;
using System.Numerics;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Xml;
using System.Xml.Linq;

namespace FiscalTributarioBrasil;

public static class FiscalRules
{
    private static readonly XNamespace NFe = "http://www.portalfiscal.inf.br/nfe";
    private static readonly Lazy<JsonElement> Catalog = new(() => {
        using var data = typeof(FiscalRules).Assembly.GetManifestResourceStream("FiscalTributarioBrasil.FiscalRules")
            ?? throw new InvalidOperationException("Missing fiscal rule catalog.");
        using var json = JsonDocument.Parse(data);
        return json.RootElement.Clone();
    });
    private readonly record struct Exact(BigInteger Coefficient, int Scale)
    {
        public static Exact operator +(Exact a, Exact b)
        {
            var scale = Math.Max(a.Scale, b.Scale);
            return new(a.Coefficient * BigInteger.Pow(10, scale - a.Scale) + b.Coefficient * BigInteger.Pow(10, scale - b.Scale), scale);
        }
        public static Exact operator -(Exact a, Exact b) => a + new Exact(-b.Coefficient, b.Scale);
        public static Exact operator *(Exact a, Exact b) => new(a.Coefficient * b.Coefficient, a.Scale + b.Scale);
    }
    private static XElement? Find(XElement? element, string path)
    {
        foreach (var name in path.Split('/')) element = element?.Element(NFe + name);
        return element;
    }
    private static string Value(XElement? element, string path) => Find(element, path)?.Value ?? "";
    private static Exact Decimal(XElement? element, string path)
    {
        var raw = Value(element, path);
        if (!Regex.IsMatch(raw, @"^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)\z")) return default;
        var point = raw.IndexOf('.');
        return new(BigInteger.Parse(raw.Replace(".", ""), CultureInfo.InvariantCulture), point < 0 ? 0 : raw.Length - point - 1);
    }
    private static BigInteger Number(string? text) =>
        BigInteger.TryParse(text, NumberStyles.Integer, CultureInfo.InvariantCulture, out var value) ? value : BigInteger.Zero;
    private static bool InvalidCnpj(string raw)
    {
        var value = raw.Trim();
        if (value.Length == 0) return false;
        if (value.Length != 14 || value.Any(c => c < '0' || c > '9') || value.All(c => c == value[0])) return true;
        for (var size = 12; size <= 13; size++)
        {
            var weighted = 0;
            for (var index = 0; index < size; index++)
                weighted += (value[index] - '0') * (2 + (size - index - 1) % 8);
            var remainder = weighted % 11;
            if (value[size] - '0' != (remainder < 2 ? 0 : 11 - remainder)) return true;
        }
        return false;
    }

    /// <summary>Return deterministic NF-e and NFC-e business-rule diagnostics.</summary>
    public static IReadOnlyList<IReadOnlyDictionary<string, string>> ValidateNFe(byte[] xml)
    {
        if (xml.Length > 50 * 1024 * 1024) throw new InvalidDataException("XML exceeds 50 MiB.");
        using var input = new MemoryStream(xml, writable: false);
        using var reader = XmlReader.Create(input, new XmlReaderSettings { DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null });
        var root = XDocument.Load(reader).Root;
        if (root?.Name != NFe + "NFe") throw new InvalidDataException("Expected NFe root.");
        var rules = Catalog.Value.GetProperty("rules");
        var issues = new List<IReadOnlyDictionary<string, string>>();
        void Emit(string id, int? index = null, string? message = null)
        {
            if (!rules.TryGetProperty(id, out var rule)) return;
            var issue = rule.EnumerateObject().ToDictionary(p => p.Name, p => p.Value.GetString()!);
            if (index.HasValue) issue["path"] = issue["path"].Replace("%d", index.Value.ToString(CultureInfo.InvariantCulture));
            if (message != null) issue["message"] = issue["message"].Replace("%s", message);
            issues.Add(issue);
        }
        var info = Find(root, "infNFe");
        var items = info?.Elements(NFe + "det").ToArray() ?? [];
        var ide = Find(info, "ide");
        var emitter = Find(info, "emit");
        var model = Value(ide, "mod");
        var purpose = Value(ide, "finNFe");
        var credit = Value(ide, "tpNFCredito");
        var debit = Value(ide, "tpNFDebito");
        var total = Find(info, "total");
        var exclusive = model == "55" && Value(emitter, "IE") == "";
        var fuel = Catalog.Value.GetProperty("fuel_codes").EnumerateArray().Select(v => v.GetString()).ToHashSet();
        for (var i = 0; i < items.Length; i++)
        {
            var code = Value(items[i], "imposto/IBSCBS/cClassTrib");
            if (fuel.Contains(code.Trim()) && Find(items[i], "prod/comb") == null) Emit("LA01-30", i, code);
        }
        if (model == "65")
            for (var i = 0; i < items.Length; i++)
                if (Value(items[i], "prod/tpCredPresIBSZFM").Trim() != "") Emit("I05k-10", i);
        var itemTribute = items.Any(item => Find(item, "imposto/IBSCBS/gTribSN") != null);
        var totalTribute = Find(total, "IBSCBSTot/gTribSN");
        if (itemTribute && totalTribute == null) Emit("W59h-10");
        if (!itemTribute && totalTribute != null) Emit("W59h-20");
        if (totalTribute != null)
            foreach (var (id, tax) in new[] { ("W59i-10", "IBS"), ("W59j-10", "CBS") })
            {
                var sum = items.Aggregate(default(Exact), (acc, item) => acc + Decimal(item, $"imposto/IBSCBS/gTribSN/g{tax}SN/v{tax}SN"));
                if ((sum - Decimal(totalTribute, $"v{tax}SN")).Coefficient != 0) Emit(id);
            }
        var refs = ide?.Elements(NFe + "NFref").Count() ?? 0;
        if (model == "55" && refs > 1 && (purpose is "2" or "4" || credit is "01" or "03" or "04")) Emit("B25-40");
        if (model == "55" && purpose == "4" && (refs > 0) == items.Any(item => Find(item, "DFeReferenciado") != null)) Emit("VC02-14");
        var seenRefs = new HashSet<(string, BigInteger?)>();
        var first = "";
        for (var i = 0; i < items.Length; i++)
        {
            var reference = Find(items[i], "DFeReferenciado");
            if (reference == null) continue;
            var key = Value(reference, "chaveAcesso");
            BigInteger? number = Find(reference, "nItem") is { } itemNumber ? Number(itemNumber.Value) : null;
            if (!seenRefs.Add((key, number))) Emit("VC02-20", i);
            if (first == "") first = key;
            else if (first != key && debit is not ("03" or "07") && purpose != "4") Emit("VC02-30", i);
            if (debit != "03" && !number.HasValue) Emit("VC03-20", i);
        }
        var seenNumbers = new HashSet<BigInteger>();
        var seenTransactions = new HashSet<string>();
        var payments = Find(info, "gPgtoVinc")?.Elements(NFe + "gPgto").ToArray() ?? [];
        for (var i = 0; i < payments.Length; i++)
        {
            if (!seenNumbers.Add(Number((string?)payments[i].Attribute("nPag")))) Emit("YC03-10", i);
            if (!seenTransactions.Add((string?)payments[i].Attribute("idTransacao") ?? "")) Emit("YC04-20", i);
            if (InvalidCnpj(Value(payments[i], "CNPJReceb"))) Emit("YC06-10", i);
        }
        if (model == "65" && Value(emitter, "IE") == "") Emit("C17-42");
        if (exclusive)
        {
            if (Value(emitter, "CNPJ") == "") Emit("C17-43");
            if (Value(emitter, "IEST") != "") Emit("C18-50");
            for (var i = 0; i < items.Length; i++)
            {
                if (purpose != "4" && credit != "03" && (Find(items[i], "imposto/ICMS") != null || Find(items[i], "imposto/ICMSUFDest") != null)) Emit("N01-10", i);
                if (Find(items[i], "imposto/IBSCBS") == null) Emit("UB12-11", i);
            }
        }
        if (purpose == "1")
            for (var i = 0; i < items.Length; i++)
            {
                var product = Find(items[i], "prod");
                if (Find(product, "vProdLiq") == null || Find(product, "vUnComLiq") == null) continue;
                var difference = Decimal(product, "vProdLiq") - Decimal(product, "vUnComLiq") * Decimal(product, "qCom");
                if (BigInteger.Abs(difference.Coefficient) * 100 > BigInteger.Pow(10, difference.Scale)) Emit("I11c-20", i);
            }
        for (var i = 0; i < items.Length; i++)
        {
            if (Find(items[i], "imposto/ICMS/ICMSPrevistoPagtoAntecip") == null) continue;
            if (model == "65") Emit("NB01-10", i);
            if (model == "55" && debit != "06" && Value(ide, "gCompraGov/tpOperGov") != "4") Emit("NB01-20", i);
        }
        var netItems = items.Where(item => Find(item, "prod/vProdLiq") != null).ToArray();
        if (netItems.Length > 0 && Find(total, "vProdLiqTot") == null) Emit("W01a-10");
        if (Find(total, "vProdLiqTot") != null && (netItems.Aggregate(default(Exact), (acc, item) => acc + Decimal(item, "prod/vProdLiq")) - Decimal(total, "vProdLiqTot")).Coefficient != 0)
            Emit("W01a-20");
        return issues;
    }
}
