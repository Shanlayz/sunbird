use std::{
   cell::RefCell,
   collections::HashMap,
};

use sunbird::plugin::{
   discord::get,
   host::{
      defer,
      now,
   },
   json::Value,
   log::{
      Level,
      write,
   },
   stores::{
      Cell,
      sql,
   },
   ui::{
      Decorator,
      Glyph,
      GlyphArt,
      Piece,
      Rendered,
      decorate,
   },
};
use sunbird_sdk::{
   Decoration,
   USER_SETTINGS,
   UserSettings,
};

#[derive(Clone, Copy, sunbird_sdk::Tag)]
enum Hook {
   Online,
   Members,
}

const ONLINE: u32 = 0xFF23A55A;
const OFFLINE: u32 = 0xFF80848E;
const TEXT: u32 = 0xFFE3E5E8;
const ACCENT: u32 = 0xFF5865F2;
const DOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="7"/></svg>"#;
const USERS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M8 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Zm8-1a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM8 14c-4 0-6 2-6 5v1h12v-1c0-3-2-5-6-5Zm8-1c-1.8 1.2-3 3.2-3 5v2h9v-1c0-3-2-5-6-5Z"/></svg>"#;

const NBSP: char = '\u{a0}';

const SEPARATORS: [(&str, char); 23] = [
   ("fr", NBSP),
   ("cs", NBSP),
   ("fi", NBSP),
   ("hu", NBSP),
   ("no", NBSP),
   ("pl", NBSP),
   ("ru", NBSP),
   ("sv", NBSP),
   ("uk", NBSP),
   ("bg", NBSP),
   ("da", '.'),
   ("de", '.'),
   ("el", '.'),
   ("es", '.'),
   ("hr", '.'),
   ("id", '.'),
   ("it", '.'),
   ("lt", '.'),
   ("nl", '.'),
   ("pt", '.'),
   ("ro", '.'),
   ("tr", '.'),
   ("vi", '.'),
];

/// How long the counts are kept before a tooltip asks for them again.
const FRESH_MS: u64 = 5 * 60_000;
/// The most servers `/users/@me/guilds` returns at once.
const PAGE: usize = 200;

#[derive(Clone, Default)]
struct Counts {
   members: Option<u64>,
   online:  Option<u64>,
}

struct State {
   counts:     HashMap<u64, Counts>,
   /// When `counts` came, 0 before they have.
   fetched_at: u64,
   /// Whether a fetch is running, so tooltips opening meanwhile start none.
   fetching:   bool,
   separator:  Option<char>,
   online:     Option<Decorator>,
   members:    Option<Decorator>,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State {
      counts:     HashMap::new(),
      fetched_at: 0,
      fetching:   false,
      separator:  None,
      online:     None,
      members:    None,
   });
}

fn number_of(record: &Value, key: &str) -> Option<u64> {
   record.get(key).and_then(|value| value.unsigned())
}

fn grouped(n: u64, separator: char) -> String {
   let digits = n.to_string();
   let mut out = String::new();
   for (index, digit) in digits.chars().enumerate() {
      if index > 0 && (digits.len() - index).is_multiple_of(3) {
         out.push(separator);
      }
      out.push(digit);
   }
   out
}

fn icon(svg: &str, color: u32) -> Piece {
   Piece {
      text:  String::new(),
      color: None,
      icons: vec![Glyph {
         art:   GlyphArt::Svg(svg.to_owned()),
         color: Some(color),
         uri:   None,
      }],
   }
}

fn number(n: u64, color: u32, separator: char) -> Piece {
   Piece {
      text:  grouped(n, separator),
      color: Some(color),
      icons: Vec::new(),
   }
}

fn label(text: &str) -> Piece {
   Piece {
      text:  text.to_owned(),
      color: Some(OFFLINE),
      icons: Vec::new(),
   }
}

fn online_row(guild: u64) -> Option<Rendered> {
   let (online, separator) = STATE.with_borrow(|state| {
      Some((
         state.counts.get(&guild)?.online,
         state.separator.unwrap_or(','),
      ))
   })?;
   Some(Rendered {
      pieces: vec![
         icon(DOT, ONLINE),
         number(online?, ONLINE, separator),
         label(" online"),
      ],
      tint:   None,
   })
}

fn members_row(guild: u64) -> Option<Rendered> {
   let (members, separator) = STATE.with_borrow(|state| {
      Some((
         state.counts.get(&guild)?.members,
         state.separator.unwrap_or(','),
      ))
   })?;
   Some(Rendered {
      pieces: vec![
         icon(USERS, ACCENT),
         number(members?, TEXT, separator),
         label(" members"),
      ],
      tint:   None,
   })
}

/// The account's language, for the thousands separator.
async fn localize() {
   let settings = sql(USER_SETTINGS.to_owned(), Vec::new()).await.ok();
   let locale = settings
      .as_ref()
      .and_then(|rows| rows.rows.first()?.first())
      .and_then(|cell| {
         match cell {
            Cell::Blob(proto) => UserSettings::new(proto).locale(),
            _ => None,
         }
      })
      .unwrap_or_default();
   let language = locale.split('-').next().unwrap_or("");
   let separator = SEPARATORS
      .iter()
      .find(|(key, _)| *key == language)
      .map_or(',', |(_, separator)| *separator);
   STATE.with_borrow_mut(|state| state.separator = Some(separator));
}

/// Every server's counts from `/users/@me/guilds`, one request per
/// [`PAGE`] servers, so the first tooltip draws both counts together and the
/// rest draw at once.
async fn fetch() -> Result<(), String> {
   if STATE.with_borrow(|state| state.separator.is_none()) {
      localize().await;
   }
   let mut counts = HashMap::new();
   let mut after = String::new();
   loop {
      let res = get(format!("/users/@me/guilds?with_counts=true&limit={PAGE}{after}"))
         .await
         .map_err(|err| err.name().to_owned())?;
      if res.status != 200 {
         return Err(format!("HTTP {}", res.status));
      }
      let page = Value::parse(&res.body).ok_or("guild list is not JSON")?.items();
      let mut last = None;
      for guild in &page {
         let Some(id) = guild.get("id").and_then(|id| id.text()) else {
            continue;
         };
         let Ok(id) = id.parse::<u64>() else {
            continue;
         };
         counts.insert(id, Counts {
            members: number_of(guild, "approximate_member_count"),
            online:  number_of(guild, "approximate_presence_count"),
         });
         last = Some(id);
      }
      match last {
         Some(last) if page.len() == PAGE => after = format!("&after={last}"),
         _ => break,
      }
   }
   STATE.with_borrow_mut(|state| {
      state.counts = counts;
      state.fetched_at = now();
      for tooltip in [&state.online, &state.members].into_iter().flatten() {
         tooltip.invalidate(None);
      }
   });
   Ok(())
}

struct MemberCount;

#[sunbird_sdk::plugin(
   platform: "desktop",
   grants: [discord_read, gateway],
   description: "Shows online and total member counts on separate modern-styled rows in server tooltips",
   version: "1.3.0",
   author: "acasamit, Shanlayz",
   tags: Hook,
)]
impl Plugin for MemberCount {
   async fn init() -> Result<(), String> {
      let online = decorate(Hook::Online.into(), Decoration::ServerTooltip.name(), 0)?;
      let members = decorate(Hook::Members.into(), Decoration::ServerTooltip.name(), 1)?;
      STATE.with_borrow_mut(|state| {
         state.online = Some(online);
         state.members = Some(members);
      });
      Ok(())
   }

   fn render(tag: Hook, id: u64) -> Option<Rendered> {
      let stale = STATE.with_borrow_mut(|state| {
         let stale = !state.fetching && now().saturating_sub(state.fetched_at) > FRESH_MS;
         state.fetching |= stale;
         stale
      });
      if stale {
         defer(tag.into(), id);
      }
      match tag {
         Hook::Online => online_row(id),
         Hook::Members => members_row(id),
      }
   }

   async fn deferred(_tag: Hook, _id: u64) {
      if let Err(err) = fetch().await {
         write(Level::Warn, &format!("member-count: {err}"));
      }
      STATE.with_borrow_mut(|state| state.fetching = false);
   }
}
