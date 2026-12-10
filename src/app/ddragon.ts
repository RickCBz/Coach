export const DDRAGON = "https://ddragon.leagueoflegends.com";

const KEY = "ddragon";

export interface DdChamp {
  /** Número del campeón: el mismo que usa el cliente de LoL. */
  key: string;
  name: string;
  image: { full: string };
}
export interface Catalog {
  version: string;
  champs: Record<string, DdChamp>;
}

const get = async (url: string) => {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${r.status} ${url}`);
  return r.json();
};

/**
 * Campeones del parche actual en el idioma pedido, para armar el pool. Se guarda uno solo (versión e idioma)
 * para no bajarlos cada vez que se abre la ventana ni depender de internet.
 */
export async function loadCatalog(locale: string): Promise<Catalog> {
  const saved = localStorage.getItem(KEY);
  const cached: (Catalog & { locale?: string }) | null = saved ? JSON.parse(saved) : null;
  const fits = (v: string) => cached && cached.version === v && cached.locale === locale;
  try {
    const [version] = await get(`${DDRAGON}/api/versions.json`);
    if (fits(version)) return cached!;
    const champs = await get(`${DDRAGON}/cdn/${version}/data/${locale}/champion.json`);
    const cat: Catalog = { version, champs: champs.data };
    try {
      localStorage.setItem(KEY, JSON.stringify({ ...cat, locale }));
    } catch {
      // Sin espacio: se usa igual, solo que se vuelve a bajar la próxima vez.
    }
    return cat;
  } catch (e) {
    // Sin internet: mejor la lista guardada, aunque sea de otro idioma, que nada.
    if (cached) return cached;
    throw e;
  }
}
