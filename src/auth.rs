use super::*;
use rand::{RngCore, rngs::OsRng};
use std::{sync::Mutex, time::Instant};

const STEAM: &str = "https://steamcommunity.com/openid/login";
const NS: &str = "http://specs.openid.net/auth/2.0";
const SELECT: &str = "http://specs.openid.net/auth/2.0/identifier_select";
const AUTH_TTL: u64 = 12 * 3600;
const FLOW_TTL: u64 = 300;

#[derive(Clone, Default)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub avatar: String,
}

#[derive(Default)]
pub struct Sessions {
    users: Mutex<HashMap<String, (Instant, Player)>>,
    pending: Mutex<HashMap<String, (Instant, String)>>,
}

fn token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn read_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .filter_map(|v| v.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}

fn set_cookie(response: &mut Response, app: &App, name: &str, value: &str, seconds: u64) {
    let secure = if app.site.scheme() == "https" {
        "; Secure"
    } else {
        ""
    };
    let s = format!(
        "{name}={value}; Path={}; HttpOnly; SameSite=Lax; Max-Age={seconds}{secure}",
        app.site.path()
    );
    response
        .headers_mut()
        .append(header::SET_COOKIE, s.parse().unwrap());
}

impl Sessions {
    pub fn player(&self, h: &HeaderMap) -> Option<Player> {
        let key = read_cookie(h, "wp_session")?;
        let users = self.users.lock().unwrap();
        users
            .get(key)
            .filter(|(until, _)| *until > Instant::now())
            .map(|(_, p)| p.clone())
    }
    pub(crate) fn create(&self, p: Player) -> Result<String> {
        let mut users = self.users.lock().unwrap();
        let now = Instant::now();
        users.retain(|_, (until, _)| *until > now);
        if users.len() >= 20000 {
            return Err(Error(StatusCode::SERVICE_UNAVAILABLE));
        }
        let id = token();
        users.insert(id.clone(), (now + Duration::from_secs(AUTH_TTL), p));
        Ok(id)
    }
    fn revoke(&self, h: &HeaderMap) {
        if let Some(id) = read_cookie(h, "wp_session") {
            self.users.lock().unwrap().remove(id);
        }
        if let Some(id) = read_cookie(h, "wp_flow") {
            self.pending.lock().unwrap().remove(id);
        }
    }
    fn begin(&self) -> Result<(String, String)> {
        let mut flows = self.pending.lock().unwrap();
        let now = Instant::now();
        flows.retain(|_, (until, _)| *until > now);
        if flows.len() >= 4096 {
            return Err(Error(StatusCode::TOO_MANY_REQUESTS));
        }
        let (cookie, state) = (token(), token());
        flows.insert(
            cookie.clone(),
            (now + Duration::from_secs(FLOW_TTL), state.clone()),
        );
        Ok((cookie, state))
    }
    fn consume(&self, h: &HeaderMap, state: &str) -> Result<()> {
        let key = read_cookie(h, "wp_flow").ok_or(DENIED)?;
        let mut pending = self.pending.lock().unwrap();
        if pending
            .get(key)
            .is_some_and(|(until, expected)| *until > Instant::now() && state == expected)
        {
            pending.remove(key);
            Ok(())
        } else {
            Err(DENIED)
        }
    }
}
fn callback(site: &Url, state: &str) -> String {
    format!("{site}login?state={state}")
}

fn validate_claim(q: &Params, return_to: &str) -> Result<String> {
    let field = |key: &str| q.get(key).map(String::as_str).unwrap_or("");
    let claimed = field("openid.claimed_id");
    let signed: Vec<_> = field("openid.signed").split(',').collect();
    if field("openid.ns") != NS
        || field("openid.mode") != "id_res"
        || field("openid.op_endpoint") != STEAM
        || field("openid.return_to") != return_to
        || claimed != field("openid.identity")
        || field("openid.sig").is_empty()
        || [
            "op_endpoint",
            "claimed_id",
            "identity",
            "return_to",
            "response_nonce",
            "assoc_handle",
        ]
        .iter()
        .any(|k| !signed.contains(k) || field(&format!("openid.{k}")).is_empty())
    {
        return Err(DENIED);
    }
    let id = claimed
        .strip_prefix("https://steamcommunity.com/openid/id/")
        .ok_or(DENIED)?;
    if id.len() != 17 || !id.starts_with('7') || !id.bytes().all(|c| c.is_ascii_digit()) {
        return Err(DENIED);
    }
    Ok(id.to_owned())
}

pub async fn login(
    State(app): State<Shared>,
    Query(mut q): Query<Params>,
    h: HeaderMap,
) -> Result<Response> {
    if q.is_empty() {
        let (flow, state) = app.sessions.begin()?;
        let mut url = Url::parse(STEAM).unwrap();
        url.query_pairs_mut().extend_pairs([
            ("openid.ns", NS),
            ("openid.mode", "checkid_setup"),
            ("openid.return_to", &callback(&app.site, &state)),
            ("openid.realm", app.site.as_str()),
            ("openid.claimed_id", SELECT),
            ("openid.identity", SELECT),
        ]);
        let mut response = Redirect::to(url.as_str()).into_response();
        set_cookie(&mut response, &app, "wp_flow", &flow, FLOW_TTL);
        return Ok(response);
    }
    let state = q.remove("state").ok_or(DENIED)?;
    app.sessions.consume(&h, &state)?;
    if q.get("openid.mode").is_some_and(|v| v == "cancel") {
        return Ok(Redirect::to(app.site.path()).into_response());
    }
    let id = validate_claim(&q, &callback(&app.site, &state))?;
    // Only the fixed Valve endpoint can attest a signed OpenID response.
    q.retain(|k, _| k.starts_with("openid."));
    q.insert("openid.mode".into(), "check_authentication".into());
    let verification = app
        .http
        .post(STEAM)
        .form(&q)
        .send()
        .await
        .map_err(|_| UPSTREAM)?;
    if !verification.status().is_success() {
        return Err(UPSTREAM);
    }
    let body = verification.text().await.map_err(|_| UPSTREAM)?;
    if !body.lines().any(|line| line == "is_valid:true") {
        return Err(DENIED);
    }
    let mut player = Player {
        id,
        ..Default::default()
    };
    if !app.steam_key.is_empty() {
        // A slow or private profile must not invalidate a successful login.
        if let Ok(profile) = profile(&app, &player.id).await {
            player.name = profile["personaname"].as_str().unwrap_or_default().into();
            player.avatar = profile["avatarmedium"]
                .as_str()
                .filter(|s| s.starts_with("https://"))
                .unwrap_or_default()
                .into();
        }
    }
    app.sessions.revoke(&h);
    let session = app.sessions.create(player)?;
    let mut response = Redirect::to(app.site.path()).into_response();
    set_cookie(&mut response, &app, "wp_flow", "", 0);
    set_cookie(&mut response, &app, "wp_session", &session, AUTH_TTL);
    Ok(response)
}

async fn profile(app: &App, id: &str) -> Result<Value> {
    let reply: Value = app
        .http
        .get("https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v0002/")
        .query(&[("key", app.steam_key.as_str()), ("steamids", id)])
        .timeout(Duration::from_millis(2500))
        .send()
        .await
        .map_err(|_| UPSTREAM)?
        .json()
        .await
        .map_err(|_| UPSTREAM)?;
    let player = &reply["response"]["players"][0];
    if player["steamid"] != id {
        return Err(UPSTREAM);
    }
    Ok(player.clone())
}

pub async fn logout(State(app): State<Shared>, h: HeaderMap) -> Result<Response> {
    same_origin(&app, &h)?;
    app.sessions.revoke(&h);
    let mut response = Redirect::to(app.site.path()).into_response();
    for name in ["wp_session", "wp_flow"] {
        set_cookie(&mut response, &app, name, "", 0);
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callback_is_browser_bound_and_single_use() {
        let sessions = Sessions::default();
        let (cookie, state) = sessions.begin().unwrap();
        let mut h = HeaderMap::new();
        assert!(sessions.consume(&h, &state).is_err());
        h.insert(header::COOKIE, format!("wp_flow={cookie}").parse().unwrap());
        assert!(sessions.consume(&h, "wrong").is_err());
        sessions.consume(&h, &state).unwrap();
        assert!(sessions.consume(&h, &state).is_err());
    }
    #[test]
    fn requires_matching_signed_fields_before_online_verification() {
        let claimed = "https://steamcommunity.com/openid/id/76561198000000000";
        let mut q: Params = [
            ("ns", NS),
            ("mode", "id_res"),
            ("op_endpoint", STEAM),
            ("return_to", "expected"),
            ("claimed_id", claimed),
            ("identity", claimed),
            ("sig", "test"),
            ("response_nonce", "nonce"),
            ("assoc_handle", "handle"),
            (
                "signed",
                "op_endpoint,claimed_id,identity,return_to,response_nonce,assoc_handle",
            ),
        ]
        .into_iter()
        .map(|(k, v)| (format!("openid.{k}"), v.to_owned()))
        .collect();
        assert_eq!(validate_claim(&q, "expected").unwrap(), "76561198000000000");
        assert!(validate_claim(&q, "other").is_err());
        q.remove("openid.signed");
        assert!(validate_claim(&q, "expected").is_err());
    }
}
