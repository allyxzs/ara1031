//! Decision-trail core: scores five practical actions for a site.

#[derive(Debug, Clone)]
pub struct Entrada {
    pub area_ha: f64,
    pub native_cover_pct: f64,
    pub water_distance_m: f64,
    pub connectivity_pct: f64,
    pub pollinator_pct: f64,
    pub goal: String,
}

#[derive(Debug, Clone)]
pub struct Acao {
    pub code: &'static str,
    pub priority: i64,
    pub effort: i64,
    pub impact: i64,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub input: Entrada,
    pub actions: Vec<Acao>,
}

fn clamp(v: f64) -> i64 {
    v.max(0.0).min(100.0).round() as i64
}

fn check(name: &str, v: f64, a: f64, b: f64) -> Result<f64, String> {
    if !v.is_finite() || v < a || v > b {
        return Err(format!("{name} out of range [{a}, {b}]: {v}"));
    }
    Ok(v)
}

impl Entrada {
    pub fn validar(&self) -> Result<(), String> {
        check("areaHa", self.area_ha, 0.01, 100_000.0)?;
        check("nativeCoverPct", self.native_cover_pct, 0.0, 100.0)?;
        check("waterDistanceM", self.water_distance_m, 0.0, 100_000.0)?;
        check("connectivityPct", self.connectivity_pct, 0.0, 100.0)?;
        check("pollinatorPct", self.pollinator_pct, 0.0, 100.0)?;
        if !matches!(self.goal.as_str(), "habitat" | "pollination" | "water") {
            return Err(format!("goal must be habitat|pollination|water: {}", self.goal));
        }
        Ok(())
    }

    /// Minimal flat-JSON reader (numbers + one string), stdlib only.
    pub fn from_json(text: &str) -> Result<Entrada, String> {
        fn num(text: &str, key: &str) -> Result<f64, String> {
            let pat = format!("\"{key}\"");
            let start = text
                .find(&pat)
                .ok_or_else(|| format!("missing field {key}"))?
                + pat.len();
            let rest = text[start..].trim_start_matches([':', ' ', '\t', '\n', '\r']);
            let end = rest
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
                .unwrap_or(rest.len());
            rest[..end]
                .parse::<f64>()
                .map_err(|_| format!("field {key} is not a number"))
        }
        fn string(text: &str, key: &str) -> Result<String, String> {
            let pat = format!("\"{key}\"");
            let start = text
                .find(&pat)
                .ok_or_else(|| format!("missing field {key}"))?
                + pat.len();
            let rest = text[start..].trim_start_matches([':', ' ', '\t', '\n', '\r']);
            let rest = rest.strip_prefix('"').ok_or("goal must be a string")?;
            let end = rest.find('"').ok_or("unterminated goal string")?;
            Ok(rest[..end].to_string())
        }
        let e = Entrada {
            area_ha: num(text, "areaHa")?,
            native_cover_pct: num(text, "nativeCoverPct")?,
            water_distance_m: num(text, "waterDistanceM")?,
            connectivity_pct: num(text, "connectivityPct")?,
            pollinator_pct: num(text, "pollinatorPct")?,
            goal: string(text, "goal")?,
        };
        e.validar()?;
        Ok(e)
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"areaHa\":{},\"nativeCoverPct\":{},\"waterDistanceM\":{},\"connectivityPct\":{},\"pollinatorPct\":{},\"goal\":\"{}\"}}",
            self.area_ha, self.native_cover_pct, self.water_distance_m,
            self.connectivity_pct, self.pollinator_pct, self.goal
        )
    }
}

/// Score the five actions; goal boosts its matching action.
pub fn orientar(e: &Entrada) -> Result<Resultado, String> {
    e.validar()?;
    let boost = |code: &str| -> f64 {
        match (e.goal.as_str(), code) {
            ("habitat", "native_planting") | ("habitat", "corridor") => 14.0,
            ("pollination", "pollinators") => 18.0,
            ("water", "riparian") => 18.0,
            _ => 0.0,
        }
    };
    let near_water = (1.0 - (e.water_distance_m / 800.0).min(1.0)) * 100.0;
    let mut actions = vec![
        Acao {
            code: "native_planting",
            priority: clamp((100.0 - e.native_cover_pct) * 0.85 + boost("native_planting")),
            effort: clamp(35.0 + e.area_ha.min(50.0)),
            impact: clamp(55.0 + (100.0 - e.native_cover_pct) * 0.4),
        },
        Acao {
            code: "corridor",
            priority: clamp((100.0 - e.connectivity_pct) * 0.8 + e.native_cover_pct * 0.15
                + boost("corridor")),
            effort: clamp(55.0 + (100.0 - e.connectivity_pct) * 0.3),
            impact: clamp(50.0 + (100.0 - e.connectivity_pct) * 0.45),
        },
        Acao {
            code: "pollinators",
            priority: clamp((100.0 - e.pollinator_pct) * 0.8 + boost("pollinators")),
            effort: clamp(25.0 + e.area_ha.min(30.0) * 0.5),
            impact: clamp(45.0 + (100.0 - e.pollinator_pct) * 0.4),
        },
        Acao {
            code: "riparian",
            priority: clamp(near_water * 0.75 + (100.0 - e.native_cover_pct) * 0.25
                + boost("riparian")),
            effort: clamp(40.0 + near_water * 0.3),
            impact: clamp(40.0 + near_water * 0.55),
        },
        Acao {
            code: "monitoring",
            priority: clamp(42.0 + (100.0 - e.native_cover_pct) * 0.2),
            effort: 20,
            impact: clamp(48.0 + e.connectivity_pct * 0.2),
        },
    ];
    actions.sort_by(|a, b| b.priority.cmp(&a.priority));
    Ok(Resultado { input: e.clone(), actions })
}

pub fn entrada_demo() -> Entrada {
    Entrada {
        area_ha: 12.5,
        native_cover_pct: 28.0,
        water_distance_m: 180.0,
        connectivity_pct: 35.0,
        pollinator_pct: 40.0,
        goal: "habitat".to_string(),
    }
}

impl Resultado {
    pub fn to_json(&self) -> String {
        let acts: Vec<String> = self
            .actions
            .iter()
            .map(|a| {
                format!(
                    "{{\"code\":\"{}\",\"priority\":{},\"effort\":{},\"impact\":{}}}",
                    a.code, a.priority, a.effort, a.impact
                )
            })
            .collect();
        format!(
            "{{\"input\":{},\"actions\":[{}],\"topAction\":\"{}\"}}",
            self.input.to_json(),
            acts.join(","),
            self.actions.first().map(|a| a.code).unwrap_or("")
        )
    }
}
