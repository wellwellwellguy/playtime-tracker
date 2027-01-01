const fs = require("fs");
const {
  exchangeNpssoForCode,
  exchangeAccessCodeForAuthTokens,
  getUserPlayedGames,
  getUserTitles,
} = require("psn-api");

const STEAM_GTA5_APP_IDS = [271590, 3240220]; // GTA V Legacy + Enhanced
const STEAM_VANITY_URL = "wellwellwellguy";

function isoDurationToHours(duration = "") {
  const h = Number((duration.match(/(\d+)H/) || [0, 0])[1]);
  const m = Number((duration.match(/(\d+)M/) || [0, 0])[1]);
  const s = Number((duration.match(/(\d+)S/) || [0, 0])[1]);
  return h + m / 60 + s / 3600;
}

function matchesGta6(name = "") {
  const n = name.toLowerCase().replace(/[^a-z0-9]/g, "");
  return (
    n.includes("grandtheftautovi") ||
    n.includes("grandtheftauto6") ||
    n.includes("gtavi") ||
    n.includes("gta6")
  );
}

function getYesterdayVienna() {
  const now = new Date();
  const yesterday = new Date(now.getTime() - 24 * 60 * 60 * 1000);
  return yesterday.toLocaleDateString("sv-SE", { timeZone: "Europe/Vienna" });
}

async function resolveSteamId(apiKey) {
  if (process.env.STEAM_ID) return process.env.STEAM_ID.trim();

  const url =
    `https://api.steampowered.com/ISteamUser/ResolveVanityURL/v1/` +
    `?key=${encodeURIComponent(apiKey)}` +
    `&vanityurl=${encodeURIComponent(STEAM_VANITY_URL)}`;

  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Steam ResolveVanityURL HTTP ${res.status}`);
  }
  const json = await res.json();
  if (json?.response?.success !== 1 || !json?.response?.steamid) {
    throw new Error("Steam Vanity-URL konnte nicht aufgelöst werden.");
  }
  return String(json.response.steamid);
}

async function fetchSteamHours(appIds = STEAM_GTA5_APP_IDS) {
  const apiKey = process.env.STEAM_API_KEY;
  if (!apiKey) {
    console.warn("Steam skipped: STEAM_API_KEY missing");
    return null;
  }

  const steamId = await resolveSteamId(apiKey);

  const url =
    `https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/` +
    `?key=${encodeURIComponent(apiKey)}` +
    `&steamid=${encodeURIComponent(steamId)}` +
    `&include_appinfo=1` +
    `&include_played_free_games=1`;

  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Steam API HTTP ${res.status}`);
  }
  const json = await res.json();
  const games = json?.response?.games || [];

  const matched = games.filter((g) => appIds.includes(Number(g.appid)));
  if (!matched.length) {
    console.warn(
      `Steam GetOwnedGames returned ${games.length} games, none matching ${appIds.join(", ")}`
    );
    return null;
  }

  const totalMinutes = matched.reduce(
    (sum, g) => sum + (typeof g.playtime_forever === "number" ? g.playtime_forever : 0),
    0
  );
  return Math.max(0, Math.floor(totalMinutes / 60));
}

(async () => {
  const npsso = process.env.PSN_NPSSO;
  if (!npsso) throw new Error("PSN_NPSSO Secret missing!");

  const accessCode = await exchangeNpssoForCode(npsso);
  const tokens = await exchangeAccessCodeForAuthTokens(accessCode);
  const authorization = { accessToken: tokens.accessToken };

  let totalHours = null;

  try {
    const played = await getUserPlayedGames(authorization, "me", { limit: 200 });
    const match = (played?.titles || []).find((t) => matchesGta6(t.name));
    if (match?.playDuration) {
      totalHours = Math.floor(isoDurationToHours(match.playDuration));
    }
  } catch {}

  if (totalHours === null) {
    const { trophyTitles = [] } = await getUserTitles(authorization, "me");
    const match = trophyTitles.find((t) => matchesGta6(t.trophyTitleName));
    if (match?.playDuration) {
      totalHours = Math.floor(isoDurationToHours(match.playDuration));
    }
  }

  if (totalHours === null) {
    throw new Error("GTA 6 nicht gefunden.");
  }

  const targetDate = getYesterdayVienna();

  let data = [];
  if (fs.existsSync("data.json")) {
    const parsed = JSON.parse(fs.readFileSync("data.json", "utf8"));
    if (Array.isArray(parsed)) data = parsed;
  }

  data.sort((a, b) => a.date.localeCompare(b.date));

  const previousEntries = data.filter(
    (d) => d.date < targetDate && typeof d.totalHours === "number"
  );
  const previousTotal =
    previousEntries.length > 0
      ? Math.floor(previousEntries[previousEntries.length - 1].totalHours)
      : totalHours;

  const hours = Math.max(0, Math.floor(totalHours - previousTotal));

  const existing = data.find((d) => d.date === targetDate);
  const pcHours =
    existing && typeof existing.pcHours === "number" && Number.isFinite(existing.pcHours)
      ? Math.max(0, Math.floor(existing.pcHours))
      : 0;

  const earlierEntries = data.filter((d) => d.date < targetDate);
  const lastEarlier = earlierEntries[earlierEntries.length - 1];

  const prevTotalPc =
    lastEarlier && typeof lastEarlier.totalPcHours === "number" && Number.isFinite(lastEarlier.totalPcHours)
      ? Math.floor(lastEarlier.totalPcHours)
      : earlierEntries.reduce(
          (sum, d) =>
            sum +
            (typeof d.pcHours === "number" && Number.isFinite(d.pcHours)
              ? Math.max(0, Math.floor(d.pcHours))
              : 0),
          0
        );

  const totalPcHours = prevTotalPc + pcHours;

  // Steam (GTA V Legacy + Enhanced als Test-AppIDs)
  const prevTotalSteam =
    lastEarlier && typeof lastEarlier.totalSteamHours === "number" && Number.isFinite(lastEarlier.totalSteamHours)
      ? Math.floor(lastEarlier.totalSteamHours)
      : earlierEntries.reduce(
          (sum, d) =>
            sum +
            (typeof d.steamHours === "number" && Number.isFinite(d.steamHours)
              ? Math.max(0, Math.floor(d.steamHours))
              : 0),
          0
        );

  let steamCumulative = null;
  try {
    steamCumulative = await fetchSteamHours(STEAM_GTA5_APP_IDS);
  } catch (err) {
    console.error("Steam fetch error:", err);
  }

  const totalSteamHours =
    steamCumulative !== null
      ? Math.max(prevTotalSteam, steamCumulative)
      : existing && typeof existing.totalSteamHours === "number" && Number.isFinite(existing.totalSteamHours)
        ? Math.floor(existing.totalSteamHours)
        : prevTotalSteam;

  const steamHours = Math.max(0, Math.floor(totalSteamHours - prevTotalSteam));

  const entry = {
    date: targetDate,
    hours,
    totalHours,
    pcHours,
    totalPcHours,
    steamHours,
    totalSteamHours,
    source: "API",
  };

  const idx = data.findIndex((d) => d.date === targetDate);
  if (idx >= 0) data[idx] = entry;
  else data.push(entry);

  data.sort((a, b) => a.date.localeCompare(b.date));
  fs.writeFileSync("data.json", JSON.stringify(data, null, 2));
})();
