# Fiscal Tributário Brasil — SDK dotnet

Biblioteca gerada por Denardo a partir do Fiscal IR canônico e das fontes oficiais auditadas por Nanda.

## API FiscalDocument para NF-e

- Família: `NFe`
- Modelo: `55`
- Leiaute: `4.00`
- Especificação: `NFe Layout 4.00 (NT 2026.010 v1.00, NT 2026.009 v1.00, NT 2026.008 v1.01, NT 2026.007 v1.11, NT 2026.006 v1.01, NT 2026.005 v1.00, NT 2026.004 v1.01, NT 2026.003 v1.00, NT 2026.002 v1.11, NT 2026.001 v1.02b, NT 2025.002 v1.53, NT 2025.001 v1.03, NT 2024.003 v1.10, NT 2024.002 v1.10, NT 2024.001 v1.20, NT 2023.005 v1.02, NT 2023.004 v1.20, NT 2023.003 v1.40, NT 2023.002 v1.02, NT 2023.001 v1.60, NT 2022.005 v1.11, NT 2022.004 v1.10, NT 2022.003 v1.11, NT 2022.002 v1.30a, NT 2022.001 v1.00, NT 2021.004 v1.35, NT 2021.003 v1.50, NT 2021.002 v1.12, NT 2021.001 v1.01, NT 2020.007 v1.40, NT 2020.006 v1.31, NT 2020.005 v1.21, NT 2020.004 v1.10, NT 2020.003 v1.00, NT 2020.002 v1.01, NT 2020.001 v1.60, NT 2019.001 v1.70, NT 2018.005 v1.52, NT 2018.004 v1.00, NT 2018.003 v1.01, NT 2018.002 v1.00, NT 2018.001 v1.10, NT 2017.002 v1.40, NT 2017.001 v1.50, NT 2016.003 v3.70, NT 2016.002 v1.61, NT 2016.001 v1.40, NT 2015.003 v1.94, NT 2015.002 v1.41, NT 2015.001 v1.30, NT 2014.004 v1.10, NT 2014.002 v1.40, NT 2014.001 v1.41, NT 2013.007 v1.03, NT 2013.005 v1.22, NT 2013.003 v1.00a, NT 2013.002 v1.00b, NT 2013.001 v1.00; 58 documentos descobertos)`
- Fiscal IR: `c8c4332036082ad71f046f6ab8c68f9b4dca489eb16b627d6d600331635b6e4e`

Consulte `sdk-manifest.json` para proveniência e hashes. Uma versão publicada não implica que toda alteração normativa esteja em produção.

## Schemas oficiais

O arquivo `fiscal-coverage.zip` contém os mesmos XSDs capturados, manifestos e tabela cClassTrib da distribuição Go. O campo `schema_path` em `schema-profiles-manifest.json` aponta para o XSD de cada serviço dentro do ZIP. Preserve a estrutura de diretórios ao extrair. A cobertura dos modelos nativos deste pacote é indicada acima.

## Modelos por serviço

Os modelos nativos de cada documento e evento são gerados a partir do mesmo catálogo de schemas do Go. O campo `native_bindings` do manifesto registra o arquivo de cada tipo raiz. Para validar o XML, extraia os XSDs, localize o `schema_path` do serviço e use a API de validação com esse XSD. O XSD verifica a estrutura do XML. Consulte as dependências da API abaixo. A seção de NF-e acima descreve a API `FiscalDocument` original.

O .NET também oferece `NativeXml.Parse<T>(xml, schemaPath, schemaDirectory)` e `NativeXml.Marshal(model, schemaPath, schemaDirectory)`. Essas funções usam System.Xml e operam diretamente sobre os modelos gerados. Use `FiscalRules.ValidateNFe(xml)` para as regras fiscais de NF-e e NFC-e.
