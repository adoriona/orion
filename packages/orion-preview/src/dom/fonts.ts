const FONT_FAMILY = "orion-preview-font";

export async function loadDomFonts(urls: string[]): Promise<string | null> {
  if (urls.length === 0) return null;
  const faces = await Promise.all(
    urls.map((url) => new FontFace(FONT_FAMILY, `url(${JSON.stringify(url)})`).load()),
  );
  // Faces of one family are tried from the last added, so the first font must be added last.
  for (let i = faces.length - 1; i >= 0; i--) document.fonts.add(faces[i]);
  return JSON.stringify(FONT_FAMILY);
}
