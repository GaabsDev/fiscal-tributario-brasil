import { execFile } from "node:child_process";
import { resolve as absolutePath } from "node:path";

/** Validate an XML file using a trusted entry XSD from the coverage archive. */
export function validateXml(schemaPath: string, xmlPath: string): Promise<void> {
  return new Promise((resolve, reject) => {
    execFile("xmllint", ["--nonet", "--noout", "--schema", absolutePath(schemaPath), absolutePath(xmlPath)],
      { timeout: 30_000 }, (error, _stdout, stderr) => {
        if (error) reject(new Error(stderr.trim() || error.message, { cause: error }));
        else resolve();
      });
  });
}
