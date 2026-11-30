using FiscalTributarioBrasil;

var document = new FiscalDocument();
Console.WriteLine($"Validation errors: {document.Validate().Count}");
