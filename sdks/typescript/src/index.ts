/** Generated from audited Fiscal IR. */
export interface FiscalDocument {
  /** Informações da Nota Fiscal eletrônica */
  infNFe: string;
  /** Campo definido pelo leiaute fiscal oficial. */
  Signature: Record<string, unknown>;
  /** Informações suplementares Nota Fiscal */
  infNFeSupl?: string;
}

export function validateDocument(value: FiscalDocument): string[] {
  const errors: string[] = [];
  if (value.infNFe === undefined || value.infNFe === null || value.infNFe === '') errors.push('infNFe is required');
  if (value.Signature === undefined || value.Signature === null) errors.push('Signature is required');
  return errors;
}
