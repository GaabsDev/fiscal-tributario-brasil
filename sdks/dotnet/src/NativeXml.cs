using System.Globalization;
using System.Reflection;
using System.Text;
using System.Xml;
using System.Xml.Linq;
using System.Xml.Schema;

namespace FiscalTributarioBrasil;

[AttributeUsage(AttributeTargets.Property)]
internal sealed class XmlFieldAttribute(string tag) : Attribute
{
    public string Tag { get; } = tag;
}

public static class NativeXml
{
    private const int MaxXml = 50 * 1024 * 1024;
    private const string RawElement = "RawElement";

    public static T Parse<T>(byte[] xml, string schemaPath, string schemaDirectory) where T : class
    {
        if (xml.Length > MaxXml) throw new InvalidDataException("XML exceeds 50 MiB.");
        using var input = new MemoryStream(xml, writable: false);
        using var reader = XmlReader.Create(input, Settings());
        var document = XDocument.Load(reader, LoadOptions.PreserveWhitespace);
        var root = document.Root ?? throw new InvalidDataException("Missing XML root.");
        if (root.Name != Root(typeof(T))) throw new InvalidDataException($"Unexpected root {root.Name}.");
        Validate(document, schemaPath, schemaDirectory);
        return (T)Decode(root, typeof(T));
    }

    public static byte[] Marshal<T>(T model, string schemaPath, string schemaDirectory) where T : class
    {
        var root = new XElement(Root(typeof(T)));
        Encode(root, model);
        var document = new XDocument(root);
        Validate(document, schemaPath, schemaDirectory);
        using var output = new MemoryStream();
        document.Save(output, SaveOptions.DisableFormatting);
        if (output.Length > MaxXml) throw new InvalidDataException("XML exceeds 50 MiB.");
        return output.ToArray();
    }

    private static XmlReaderSettings Settings() => new() {
        DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null, MaxCharactersInDocument = MaxXml
    };

    private sealed class LocalSchemas(string root) : XmlResolver
    {
        private readonly string directory = Path.GetFullPath(root);
        public override System.Net.ICredentials? Credentials { set { } }
        public override object GetEntity(Uri uri, string? role, Type? ofObjectToReturn)
        {
            if (!uri.IsFile || uri.IsUnc) throw new XmlException("Only local schema files are allowed.");
            var path = Path.GetFullPath(uri.LocalPath);
            var relative = Path.GetRelativePath(directory, path);
            if (Path.IsPathRooted(relative) || relative == ".." || relative.StartsWith(".." + Path.DirectorySeparatorChar, StringComparison.Ordinal))
                throw new XmlException("Schema is outside its captured directory.");
            // Some captured XML Signature schemas advertise a DTD. Ignore
            // only that declaration in trusted XSDs. Document XML still
            // prohibits DTDs, and declared entities are never expanded.
            using var input = File.OpenRead(path);
            var settings = Settings();
            settings.DtdProcessing = DtdProcessing.Ignore;
            using var reader = XmlReader.Create(input, settings, uri.AbsoluteUri);
            var schema = XDocument.Load(reader, LoadOptions.PreserveWhitespace);
            foreach (var pattern in schema.Descendants(XName.Get("pattern", XmlSchema.Namespace)))
            {
                var value = pattern.Attribute("value");
                if (value != null) value.Value = XsdPattern(value.Value);
            }
            var buffer = new MemoryStream();
            schema.Save(buffer, SaveOptions.DisableFormatting);
            buffer.Position = 0;
            return buffer;
        }
    }

    // In XSD regex syntax ^ and $ are literal outside character groups.
    // System.Xml's regex engine otherwise treats them as positional anchors.
    private static string XsdPattern(string pattern)
    {
        var result = new StringBuilder(pattern.Length);
        var depth = 0;
        for (var i = 0; i < pattern.Length; i++)
        {
            var current = pattern[i];
            if (current == '\\' && i + 1 < pattern.Length)
            {
                result.Append(current).Append(pattern[++i]);
                continue;
            }
            if (current == '[') depth++;
            else if (current == ']' && depth > 0) depth--;
            else if (depth == 0 && current is '^' or '$') result.Append('\\');
            result.Append(current);
        }
        return result.ToString();
    }

    private static void Validate(XDocument document, string schemaPath, string schemaDirectory)
    {
        var resolver = new LocalSchemas(schemaDirectory);
        var uri = new Uri(Path.GetFullPath(schemaPath));
        using var stream = (Stream)resolver.GetEntity(uri, null, typeof(Stream));
        using var reader = XmlReader.Create(stream, Settings(), uri.AbsoluteUri);
        var schemas = new XmlSchemaSet { XmlResolver = resolver };
        schemas.Add(null, reader);
        document.Validate(schemas, (_, error) => throw error.Exception);
    }

    private static XName Name(string tag)
    {
        var split = tag.IndexOf(' ');
        return split < 0 ? XName.Get(tag) : XName.Get(tag[(split + 1)..], tag[..split]);
    }

    private static (PropertyInfo Property, string Name, string[] Options)[] Layout(Type type) =>
        type.GetProperties()
            .Select(p => (Property: p, Tag: p.GetCustomAttribute<XmlFieldAttribute>()?.Tag))
            .Where(p => p.Tag != null)
            .Select(p => {
                var tags = p.Tag!.Split(',');
                return (p.Property, tags[0], tags[1..]);
            }).ToArray();

    private static XName Root(Type type) =>
        Name(Layout(type).Single(field => field.Property.Name == "XMLName").Name);

    private static string Inner(XElement node) =>
        string.Concat(node.Nodes().Select(child => child.ToString(SaveOptions.DisableFormatting)));

    private static XmlAttribute[] Attributes(IEnumerable<XAttribute> attributes)
    {
        var owner = new XmlDocument();
        return attributes.Select(a => {
            var value = owner.CreateAttribute(a.Name.LocalName, a.Name.NamespaceName);
            value.Value = a.Value;
            return value;
        }).ToArray();
    }

    private static object? Atomic(Type type, string? text)
    {
        if (text == null) return null;
        type = Nullable.GetUnderlyingType(type) ?? type;
        return type == typeof(string) ? text : Activator.CreateInstance(type, text);
    }

    private static object Decode(XElement node, Type type)
    {
        type = Nullable.GetUnderlyingType(type) ?? type;
        if (type == typeof(string) || type.IsValueType) return Atomic(type, node.Value)!;
        if (type.Name == RawElement)
            return Activator.CreateInstance(type, node.Name.ToString(), Attributes(node.Attributes().Where(a => !a.IsNamespaceDeclaration)), Inner(node))!;
        var model = Activator.CreateInstance(type)!;
        var layout = Layout(type);
        var seenElements = new HashSet<XElement>();
        var seenAttrs = new HashSet<XName>();
        foreach (var (property, name, options) in layout)
        {
            if (options.Contains("any")) continue;
            object? value;
            if (property.Name == "XMLName") value = node.Name.ToString();
            else if (name == "" && options.Length == 0) value = Decode(node, property.PropertyType);
            else if (options.Contains("chardata")) value = Atomic(property.PropertyType, string.Concat(node.Nodes().OfType<XText>().Select(t => t.Value)));
            else if (options.Contains("innerxml")) value = Inner(node);
            else if (options.Contains("attr"))
            {
                var attribute = Name(name);
                seenAttrs.Add(attribute);
                value = Atomic(property.PropertyType, node.Attribute(attribute)?.Value);
            }
            else
            {
                var matches = node.Elements(Name(name)).ToArray();
                foreach (var match in matches) seenElements.Add(match);
                value = DecodeChildren(matches, property.PropertyType);
            }
            property.SetValue(model, value);
        }
        foreach (var (property, _, options) in layout.Where(field => field.Options.Contains("any")))
        {
            property.SetValue(model, options.Contains("attr")
                ? Attributes(node.Attributes().Where(a => !a.IsNamespaceDeclaration && !seenAttrs.Contains(a.Name)))
                : DecodeChildren(node.Elements().Where(child => !seenElements.Contains(child)).ToArray(), property.PropertyType));
        }
        return model;
    }

    private static object? DecodeChildren(XElement[] nodes, Type type)
    {
        if (!type.IsArray) return nodes.Length == 0 ? null : Decode(nodes[0], type);
        var item = type.GetElementType()!;
        var array = Array.CreateInstance(item, nodes.Length);
        for (var i = 0; i < nodes.Length; i++) array.SetValue(Decode(nodes[i], item), i);
        return array;
    }

    private static string Text(object value) => value as string ??
        value.GetType().GetProperty("Value")?.GetValue(value)?.ToString() ??
        Convert.ToString(value, CultureInfo.InvariantCulture) ?? "";

    private static void AddInner(XElement node, string text)
    {
        using var input = new StringReader("<fragment>" + text + "</fragment>");
        using var reader = XmlReader.Create(input, Settings());
        node.Add(XElement.Load(reader, LoadOptions.PreserveWhitespace).Nodes().ToArray());
    }

    private static void Encode(XElement node, object model)
    {
        foreach (var (property, name, options) in Layout(model.GetType()))
        {
            var value = property.GetValue(model);
            if (property.Name == "XMLName" || value == null) continue;
            if (name == "" && options.Length == 0) Encode(node, value);
            else if (options.Contains("chardata")) node.Add(new XText(Text(value)));
            else if (options.Contains("innerxml")) AddInner(node, Text(value));
            else if (options.Contains("attr"))
            {
                if (value is XmlAttribute[] attrs)
                    foreach (var attribute in attrs) node.SetAttributeValue(XName.Get(attribute.LocalName, attribute.NamespaceURI), attribute.Value);
                else node.SetAttributeValue(Name(name), Text(value));
            }
            else
            {
                foreach (var item in value is Array array ? array.Cast<object>() : new[] { value })
                {
                    var type = item.GetType();
                    if (type.Name == RawElement)
                    {
                        var rawName = (string)type.GetProperty("XmlName")!.GetValue(item)!;
                        var child = new XElement(XName.Get(rawName));
                        foreach (var attr in (XmlAttribute[])type.GetProperty("Attrs")!.GetValue(item)!)
                            child.SetAttributeValue(XName.Get(attr.LocalName, attr.NamespaceURI), attr.Value);
                        AddInner(child, (string)type.GetProperty("InnerXML")!.GetValue(item)!);
                        node.Add(child);
                    }
                    else if (type.IsValueType || item is string) node.Add(new XElement(Name(name), Text(item)));
                    else
                    {
                        var child = new XElement(Name(name));
                        Encode(child, item);
                        node.Add(child);
                    }
                }
            }
        }
    }
}
