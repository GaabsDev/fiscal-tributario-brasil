# Changelog — Fiscal Tributário Brasil

Todas as alterações notáveis neste projeto são documentadas deterministicamente neste arquivo.
O formato baseia-se no [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e adere ao [Semantic Versioning](https://semver.org/lang/pt-BR/).

## [v0.4.0] - 2026-11-30

### Especificações

- Documentos e serviços gerados: consulte a matriz do README e docs/SCHEMAS_E_SERVICOS.md.
- Referências normativas e schemas capturados: consulte schema-profiles-manifest.json e fiscal-sources-manifest.json.
- NFe leiaute 4.00.
- NT 2025.002 v1.53.
- NT 2026.005 v1.00.
- NT 2026.006 v1.01.
- NT 2026.007 v1.11.
- NT 2026.008 v1.01.
- NT 2026.009 v1.00.
- NT 2026.010 v1.00.
- Fiscal IR Hash: `c8c4332036082ad71f046f6ab8c68f9b4dca489eb16b627d6d600331635b6e4e`
- Source Set Hash: `4c1a65d5b9396daa1d286402e67ba75af40539b26c60df5b9ded1cdf5583be86`

### Regras fiscais

- Regra B25-40 (Rejeição 255)
- Regra C17-42 (Rejeição 156)
- Regra C17-43 (Rejeição 157)
- Regra C18-50 (Rejeição 158)
- Regra I11c-20 (Rejeição 1279)
- Regra N01-10 (Rejeição 161)
- Regra NB01-10 (Rejeição 1280)
- Regra NB01-20 (Rejeição 1280)
- Regra UB12-11 (Rejeição 162)
- Regra VC02-14 (Rejeição 321)
- Regra VC02-20 (Rejeição 1072)
- Regra VC02-30 (Rejeição 1130)
- Regra VC03-20 (Rejeição 1048)
- Regra W01a-10 (Rejeição 1282)
- Regra W01a-20 (Rejeição 1283)
- Regra W59h-10 (Rejeição 1275): exige o total gTribSN quando ao menos um item informa gTribSN
- Regra W59h-20 (Rejeição 1276): proíbe o total gTribSN quando nenhum item informa gTribSN
- Regra W59i-10 (Rejeição 1277): confere vIBSSN total com a soma exata dos itens
- Regra W59j-10 (Rejeição 1284): confere vCBSSN total com a soma exata dos itens
- Regra YC03-10 (Rejeição 215)
- Regra YC04-20 (Rejeição 215)
- Regra YC06-10 (Rejeição 1274)

### Correções

- Consulte as alterações de API e regras acima; correções não são presumidas sem evidências.


## Modelos e serviços

24 perfis e 473 schemas de entrada gerados. Referências normativas, caminhos de importação e hashes estão em schema-profiles-manifest.json.

- NF-e: modelo 55.
- NFC-e: modelo 65.
- CT-e: modelo 57.
- CT-e: modelo 57 (simples_nacional).
- CT-e OS: modelo 67.
- CT-e OS: modelo 67 (simples_nacional).
- GTV-e: modelo 64.
- GTV-e: modelo 64 (simples_nacional).
- MDF-e: modelo 58.
- BP-e: modelo 63.
- BP-e: modelo 63 (simples_nacional).
- NFCom: modelo 62.
- NFCom: modelo 62 (simples_nacional).
- NF3e: modelo 66.
- NFS-e Nacional: modelo NFS.
- DC-e: modelo 99.
- NFAg: modelo 75.
- NFGas: modelo 76.
- NF-e ABI: modelo 77.
- NFS-e Via: modelo NFSVia.
- NF-e Ouro: modelo Ouro.
- DAO: modelo DAO.
- DeRE: modelo DeRE (prévia técnica).
- DeRE: modelo DeRE (produção).

## Validação

978 testes de topo aprovados; 978 funções de teste geradas. Cobertura global: 55.43%. gofmt e go vet 100% em conformidade sem advertências.
