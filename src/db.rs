use super::*;
use sqlx::{Row, query};

// Upserts must be isolated by account, team and (for paints) weapon.
// Refuse incompatible schemas rather than modifying tables owned by the game plugin.
pub async fn check_schema(db: &MySqlPool) -> Result<()> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT s.TABLE_NAME, t.ENGINE,
          GROUP_CONCAT(IF(s.SUB_PART IS NULL,COALESCE(s.COLUMN_NAME,'?'),'?') ORDER BY s.COLUMN_NAME SEPARATOR ',')
         FROM information_schema.STATISTICS s
         JOIN information_schema.TABLES t USING(TABLE_SCHEMA,TABLE_NAME)
         WHERE s.TABLE_SCHEMA=DATABASE() AND s.NON_UNIQUE=0 AND s.TABLE_NAME LIKE 'wp_player_%'
         GROUP BY s.TABLE_NAME,t.ENGINE,s.INDEX_NAME",
    )
    .fetch_all(db)
    .await?;
    for (name, key) in [
        ("wp_player_agents", "steamid"),
        ("wp_player_skins", "steamid,weapon_defindex,weapon_team"),
        ("wp_player_knife", "steamid,weapon_team"),
        ("wp_player_gloves", "steamid,weapon_team"),
        ("wp_player_music", "steamid,weapon_team"),
        ("wp_player_pins", "steamid,weapon_team"),
    ] {
        // ON DUPLICATE KEY also fires for other unique indexes. A shorter
        // key could silently update another player, team or weapon.
        let indexes = rows.iter().filter(|(table, _, _)| table == name);
        if !indexes
            .clone()
            .any(|(_, engine, cols)| engine == "InnoDB" && cols == key)
            || indexes
                .clone()
                .any(|(_, _, cols)| !key.split(',').all(|k| cols.split(',').any(|c| c == k)))
        {
            eprintln!("Check InnoDB engine and unique indexes: {name} ({key})");
            return Err(BAD);
        }
    }
    query("SELECT weapon_sticker_4,weapon_keychain,weapon_stattrak_count FROM wp_player_skins LIMIT 0").execute(db).await?;
    Ok(())
}

fn teams(id: i32) -> &'static [&'static str] {
    match id {
        2 => &["t"],
        3 => &["ct"],
        _ => &["t", "ct"],
    }
}

pub async fn read(db: &MySqlPool, player: Option<&auth::Player>) -> Result<Value> {
    let guest = auth::Player::default();
    let p = player.unwrap_or(&guest);
    let mut result = json!({
        "steamid":p.id,"steam_personaname":p.name,"steam_avatar":p.avatar,
        "selected_skins":{"t":{},"ct":{}},
        "selected_knife":{"t":"weapon_knife_t","ct":"weapon_knife"},
        "selected_glove":{"t":-1,"ct":-1},"selected_music":{"t":-1,"ct":-1},
        "selected_pin":{"t":-1,"ct":-1},"selected_agents":{"t":"","ct":""}
    });
    if p.id.is_empty() {
        return Ok(result);
    }
    let mut tx = db.begin().await?;
    // Shared rows precede team overrides, matching WeaponSynchronization.cs.
    for row in query("SELECT * FROM wp_player_skins WHERE steamid=? ORDER BY weapon_team")
        .bind(&p.id)
        .fetch_all(&mut *tx)
        .await?
    {
        let def = row.try_get::<i32, _>("weapon_defindex")?.to_string();
        let mut skin = json!({
            "weapon_paint_id":row.try_get::<i32,_>("weapon_paint_id")?,
            "weapon_seed":row.try_get::<i32,_>("weapon_seed")?,
            "weapon_wear":row.try_get::<f32,_>("weapon_wear")?,
            "weapon_stattrak":row.try_get::<i8,_>("weapon_stattrak")?,
            "weapon_nametag":row.try_get::<Option<String>,_>("weapon_nametag")?,
            "weapon_keychain":row.try_get::<String,_>("weapon_keychain")?
        });
        for i in 0..5 {
            let key = format!("weapon_sticker_{i}");
            skin[&key] = json!(row.try_get::<String, _>(key.as_str())?);
        }
        for &team in teams(row.try_get("weapon_team")?) {
            result["selected_skins"][team][&def] = skin.clone();
        }
    }
    for (team, knife) in sqlx::query_as::<_, (i32, String)>(
        "SELECT weapon_team,knife FROM wp_player_knife WHERE steamid=? ORDER BY weapon_team",
    )
    .bind(&p.id)
    .fetch_all(&mut *tx)
    .await?
    {
        for &key in teams(team) {
            result["selected_knife"][key] = json!(knife);
        }
    }
    for (field, sql) in [
        (
            "selected_music",
            "SELECT weapon_team,music_id FROM wp_player_music WHERE steamid=? ORDER BY weapon_team",
        ),
        (
            "selected_pin",
            "SELECT weapon_team,id FROM wp_player_pins WHERE steamid=? ORDER BY weapon_team",
        ),
        (
            "selected_glove",
            "SELECT weapon_team,weapon_defindex FROM wp_player_gloves WHERE steamid=? ORDER BY weapon_team",
        ),
    ] {
        for (team, id) in sqlx::query_as::<_, (i32, i32)>(sql)
            .bind(&p.id)
            .fetch_all(&mut *tx)
            .await?
        {
            for &key in teams(team) {
                result[field][key] = if field == "selected_glove" {
                    json!(
                        result["selected_skins"][key][id.to_string()]["weapon_paint_id"]
                            .as_i64()
                            .unwrap_or(-1)
                    )
                } else {
                    json!(id)
                };
            }
        }
    }
    if let Some((t, ct)) = sqlx::query_as::<_, (Option<String>, Option<String>)>(
        "SELECT agent_t,agent_ct FROM wp_player_agents WHERE steamid=?",
    )
    .bind(&p.id)
    .fetch_optional(&mut *tx)
    .await?
    {
        result["selected_agents"] = json!({"t":t.unwrap_or_default(),"ct":ct.unwrap_or_default()});
    }
    tx.commit().await?;
    Ok(result)
}

fn number<T: std::str::FromStr + PartialOrd + Copy>(value: &Value, min: T, max: T) -> Result<T> {
    // Vuetify text fields send strings; catalog items may be numbers.
    let parsed = match value {
        Value::Number(n) => n.to_string().parse::<T>(),
        Value::String(s) => s.parse::<T>(),
        _ => return Err(BAD),
    }
    .map_err(|_| BAD)?;
    if parsed >= min && parsed <= max {
        Ok(parsed)
    } else {
        Err(BAD)
    }
}
fn accessory(value: &Value, sticker: bool) -> Result<&str> {
    let raw = value.as_str().filter(|s| s.len() <= 128).ok_or(BAD)?;
    let fields = raw.split(';').collect::<Vec<_>>();
    if fields.len() != if sticker { 7 } else { 5 } {
        return Err(BAD);
    }
    for (i, field) in fields.iter().enumerate() {
        if i == 0 || (sticker && i == 1) || (!sticker && i == 4) {
            field.parse::<u32>().map_err(|_| BAD)?;
        } else {
            let n = field.parse::<f32>().map_err(|_| BAD)?;
            if !n.is_finite() || (sticker && i == 4 && !(0.0..=1.0).contains(&n)) {
                return Err(BAD);
            }
        }
    }
    Ok(raw)
}
fn model(value: &Value) -> Result<&str> {
    value
        .as_str()
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 64
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_/-".contains(&b))
        })
        .ok_or(BAD)
}

pub async fn write(db: &MySqlPool, id: &str, action: &str, body: &Value) -> Result<()> {
    let team: i32 = match body["team"].as_str() {
        Some("terrorists") => 2,
        Some("counter-terrorists") => 3,
        _ => return Err(BAD),
    };
    match action {
        "set-music" | "set-pin" => {
            let (table, col, field) = if action == "set-pin" {
                ("wp_player_pins", "id", "pin_id")
            } else {
                ("wp_player_music", "music_id", "music_id")
            };
            let item = number(&body[field], -1, i32::MAX)?;
            if item == -1 {
                query(&format!(
                    "DELETE FROM {table} WHERE steamid=? AND weapon_team=?"
                ))
                .bind(id)
                .bind(team)
                .execute(db)
                .await?;
            } else {
                query(&format!(
                    "INSERT INTO {table}(steamid,weapon_team,{col}) VALUES(?,?,?)
                       ON DUPLICATE KEY UPDATE {col}=VALUES({col})"
                ))
                .bind(id)
                .bind(team)
                .bind(item)
                .execute(db)
                .await?;
            }
        }
        "set-knife" => {
            let knife = model(&body["knife"])?;
            if !knife.starts_with("weapon_knife") && knife != "weapon_bayonet" {
                return Err(BAD);
            }
            query(
                "INSERT INTO wp_player_knife(steamid,weapon_team,knife) VALUES(?,?,?)
                   ON DUPLICATE KEY UPDATE knife=VALUES(knife)",
            )
            .bind(id)
            .bind(team)
            .bind(knife)
            .execute(db)
            .await?;
        }
        "set-agent" => {
            let name = model(&body["model"])?;
            let column = if team == 2 { "agent_t" } else { "agent_ct" };
            query(&format!(
                "INSERT INTO wp_player_agents(steamid,{column}) VALUES(?,?)
                   ON DUPLICATE KEY UPDATE {column}=VALUES({column})"
            ))
            .bind(id)
            .bind((name != "null").then_some(name))
            .execute(db)
            .await?;
        }
        "set-glove" => glove(db, id, team, body).await?,
        "set-skin" => skin(db, id, team, body).await?,
        _ => return Err(MISSING),
    }
    Ok(())
}

async fn glove(db: &MySqlPool, id: &str, team: i32, v: &Value) -> Result<()> {
    let paint = number(&v["paint"], -1, i32::MAX)?;
    let def = number(&v["defIndex"], -1, 65535)?;
    let mut tx = db.begin().await?;
    if paint == -1 {
        query("DELETE s FROM wp_player_skins s JOIN wp_player_gloves g USING (steamid,weapon_team,weapon_defindex)
               WHERE g.steamid=? AND g.weapon_team=?")
            .bind(id).bind(team).execute(&mut *tx).await?;
        query("DELETE FROM wp_player_gloves WHERE steamid=? AND weapon_team=?")
            .bind(id)
            .bind(team)
            .execute(&mut *tx)
            .await?;
    } else {
        if !matches!(def, 4725 | 5027 | 5030..=5035) {
            return Err(BAD);
        }
        query(
            "INSERT INTO wp_player_gloves (steamid,weapon_team,weapon_defindex) VALUES (?,?,?)
               ON DUPLICATE KEY UPDATE weapon_defindex=VALUES(weapon_defindex)",
        )
        .bind(id)
        .bind(team)
        .bind(def)
        .execute(&mut *tx)
        .await?;
        query("INSERT INTO wp_player_skins (steamid,weapon_team,weapon_defindex,weapon_paint_id,weapon_wear,weapon_seed)
               VALUES (?,?,?,?,0.001,0) ON DUPLICATE KEY UPDATE weapon_paint_id=VALUES(weapon_paint_id)")
            .bind(id).bind(team).bind(def).bind(paint).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn skin(db: &MySqlPool, id: &str, team: i32, v: &Value) -> Result<()> {
    let name = v["nametag"]
        .as_str()
        .filter(|s| s.chars().count() <= 128)
        .ok_or(BAD)?;
    let fifth = v.get("sticker4").map(|s| accessory(s, true)).transpose()?;
    // Leave the plugin's kill count alone, and preserve slot five on four-slot clients.
    query(
        "INSERT INTO wp_player_skins
        (steamid,weapon_team,weapon_defindex,weapon_paint_id,weapon_wear,weapon_seed,
        weapon_nametag,weapon_stattrak,weapon_keychain,weapon_sticker_0,weapon_sticker_1,
        weapon_sticker_2,weapon_sticker_3,weapon_sticker_4)
        VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,COALESCE(?,'0;0;0;0;0;0;0'))
        ON DUPLICATE KEY UPDATE weapon_paint_id=VALUES(weapon_paint_id),
        weapon_wear=VALUES(weapon_wear),weapon_seed=VALUES(weapon_seed),
        weapon_nametag=VALUES(weapon_nametag),weapon_stattrak=VALUES(weapon_stattrak),
        weapon_keychain=VALUES(weapon_keychain),weapon_sticker_0=VALUES(weapon_sticker_0),
        weapon_sticker_1=VALUES(weapon_sticker_1),weapon_sticker_2=VALUES(weapon_sticker_2),
        weapon_sticker_3=VALUES(weapon_sticker_3),weapon_sticker_4=COALESCE(?,weapon_sticker_4)",
    )
    .bind(id)
    .bind(team)
    .bind(number(&v["defIndex"], 1, 65535)?)
    .bind(number(&v["paint"], 0, i32::MAX)?)
    .bind(number(&v["wear"], 0f32, 1.)?)
    .bind(number(&v["seed"], 0, 1000)?)
    .bind((!name.is_empty()).then_some(name))
    .bind(number(&v["stattrack"], 0, 1)?)
    .bind(accessory(&v["keychain"], false)?)
    .bind(accessory(&v["sticker0"], true)?)
    .bind(accessory(&v["sticker1"], true)?)
    .bind(accessory(&v["sticker2"], true)?)
    .bind(accessory(&v["sticker3"], true)?)
    .bind(fifth)
    .bind(fifth)
    .execute(db)
    .await?;
    Ok(())
}
