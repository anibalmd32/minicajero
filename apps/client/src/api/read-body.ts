/** Lee el cuerpo de una respuesta: JSON si lo declara, texto si no, `undefined` si viene vacío. */
export async function readBody(response: Response): Promise<unknown> {
  const text = await response.text();
  if (text === "") return undefined;
  const isJson = (response.headers.get("content-type") ?? "").includes("application/json");
  if (!isJson) return text;
  try {
    return JSON.parse(text);
  } catch {
    return text;
  }
}
