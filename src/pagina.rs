//! Trilingual interface (EN default, PT, ES) — selector + localStorage.
pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1031</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;
background:#090d12;color:#eef4f8;min-height:100vh;
background-image:radial-gradient(720px 420px at 85% -10%,#2dd4bf33,transparent 60%),
radial-gradient(640px 460px at -10% 110%,#a3e63526,transparent 60%)}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;min-width:0}
.badge{background:linear-gradient(135deg,#2dd4bf,#a3e635);color:#0a0e12;font-weight:800;
border-radius:16px;padding:12px 14px;font-size:20px}
h1{margin:0;font-size:clamp(24px,4vw,38px);letter-spacing:.2px}
.sub{color:#a8b6c2;margin:4px 0 0;max-width:640px}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);
border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#cfe0ea;padding:7px 16px;border-radius:999px;
font-weight:700;cursor:pointer;font-size:14px}
.langs button.on{background:#2dd4bf;color:#0a0e12}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.13);border-radius:22px;
padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.pill{display:inline-block;padding:5px 13px;border-radius:999px;background:rgba(255,255,255,.08);
border:1px solid rgba(255,255,255,.15);font-size:13px;color:#d7e5ee}
.btn{background:linear-gradient(135deg,#2dd4bf,#a3e635);color:#0a0e12;border:0;border-radius:999px;
padding:12px 26px;font-weight:800;font-size:15px;cursor:pointer}
.btn:hover{filter:brightness(1.1)}
label{display:block;font-size:13px;color:#a8b6c2;margin:14px 0 6px}
input[type=range]{width:100%;accent-color:#2dd4bf}
input[type=number],select{width:100%;background:rgba(0,0,0,.35);color:#eef4f8;
border:1px solid rgba(255,255,255,.2);border-radius:12px;padding:10px 12px;font-size:15px}
.val{color:#2dd4bf;font-weight:800}
.big{font-size:clamp(38px,6vw,62px);font-weight:850;line-height:1}
.mut{color:#a8b6c2} .grid{display:grid;gap:16px}
footer{margin-top:26px;color:#7e8fa0;font-size:13px;display:flex;flex-wrap:wrap;gap:8px}

.layout{display:grid;grid-template-columns:minmax(280px,370px) 1fr;gap:20px;margin-top:20px}
@media(max-width:840px){.layout{grid-template-columns:1fr}}
h2{margin:0 0 8px;font-size:19px}
.trail{position:relative;display:grid;gap:16px;padding-left:8px}
.trail:before{content:"";position:absolute;left:37px;top:14px;bottom:14px;width:4px;border-radius:4px;
background:repeating-linear-gradient(180deg,#2dd4bf 0 8px,transparent 8px 18px);opacity:.75}
.stop{display:grid;grid-template-columns:60px 1fr;gap:16px;align-items:start;position:relative}
.stop:nth-child(even){margin-left:44px}
@media(max-width:560px){.stop:nth-child(even){margin-left:0}}
.marker{width:60px;height:60px;border-radius:50%;display:grid;place-items:center;font-weight:850;
font-size:24px;color:#06231f;background:linear-gradient(135deg,#2dd4bf,#a3e635);
box-shadow:0 0 28px #2dd4bf55;z-index:1}
.stop .meta{display:flex;flex-wrap:wrap;gap:7px;margin:10px 0}
.bar{height:9px;border-radius:99px;background:rgba(255,255,255,.12);overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#2dd4bf,#a3e635)}

</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand"><div class="badge">1031</div>
    <div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div></div>
  <nav class="langs" aria-label="Language">
    <button type="button" data-lang="en">EN</button>
    <button type="button" data-lang="pt">PT</button>
    <button type="button" data-lang="es">ES</button>
  </nav>
</header>

<main class="layout">
  <section class="card">
    <h2 data-i18n="site"></h2>
    <div id="sliders"></div>
    <label data-i18n="goal"></label>
    <select id="f-goal">
      <option value="habitat" data-i18n="goal_habitat"></option>
      <option value="pollination" data-i18n="goal_pollination"></option>
      <option value="water" data-i18n="goal_water"></option>
    </select>
    <p style="margin-top:20px"><button class="btn" id="go" data-i18n="guide"></button></p>
    <p class="mut" id="err"></p>
  </section>
  <section>
    <h2 data-i18n="trail" style="margin:4px 4px 14px"></h2>
    <div class="trail" id="trail"></div>
  </section>
</main>

<footer><span class="pill" data-i18n="local"></span><span class="pill">127.0.0.1</span>
<span class="pill" data-i18n="demoNote"></span></footer>
</div>
<script>
"use strict";
const I18N = {
 "en": {
  "title": "Biodiversity Guide",
  "subtitle": "An interpretive trail for practical decisions: native planting, corridors, pollinators, monitoring.",
  "local": "Local & private",
  "demoNote": "Demo data is fictional",
  "site": "Your site",
  "area": "Area (ha)",
  "nativeCover": "Native cover (%)",
  "waterDistance": "Distance to water (m)",
  "connectivity": "Connectivity to habitat (%)",
  "pollinators": "Pollinator presence (%)",
  "goal": "Main goal",
  "goal_habitat": "Wildlife habitat",
  "goal_pollination": "Crop pollination",
  "goal_water": "Water protection",
  "guide": "Walk the trail",
  "trail": "Decision trail",
  "priority": "priority",
  "effort": "effort",
  "impact": "impact",
  "firstStep": "First step",
  "act_native_planting": "Native planting",
  "act_corridor": "Habitat corridor",
  "act_pollinators": "Pollinator support",
  "act_riparian": "Riparian buffer",
  "act_monitoring": "Monitoring routine",
  "step_native_planting": "List local native species and plant in mixed clusters this rainy season.",
  "step_corridor": "Map the shortest gap to the nearest habitat and secure a planted strip.",
  "step_pollinators": "Sow a flowering strip with bloom in every season; cut pesticide drift.",
  "step_riparian": "Fence the water margin and revegetate the buffer before the rains.",
  "step_monitoring": "Fix photo points and count species monthly with the same effort.",
  "error": "Could not build the trail — check the inputs."
 },
 "pt": {
  "title": "Guia de Biodiversidade",
  "subtitle": "Uma trilha interpretativa para decisões práticas: plantio nativo, corredores, polinizadores, monitoramento.",
  "local": "Local e privado",
  "demoNote": "Dados da demo são fictícios",
  "site": "Seu local",
  "area": "Área (ha)",
  "nativeCover": "Cobertura nativa (%)",
  "waterDistance": "Distância até a água (m)",
  "connectivity": "Conectividade com habitat (%)",
  "pollinators": "Presença de polinizadores (%)",
  "goal": "Objetivo principal",
  "goal_habitat": "Habitat para fauna",
  "goal_pollination": "Polinização de cultivos",
  "goal_water": "Proteção da água",
  "guide": "Percorrer a trilha",
  "trail": "Trilha de decisão",
  "priority": "prioridade",
  "effort": "esforço",
  "impact": "impacto",
  "firstStep": "Primeiro passo",
  "act_native_planting": "Plantio nativo",
  "act_corridor": "Corredor de habitat",
  "act_pollinators": "Apoio a polinizadores",
  "act_riparian": "Faixa de proteção ripária",
  "act_monitoring": "Rotina de monitoramento",
  "step_native_planting": "Liste espécies nativas locais e plante em núcleos mistos nesta estação chuvosa.",
  "step_corridor": "Mapeie a menor distância até o habitat mais próximo e garanta uma faixa plantada.",
  "step_pollinators": "Semeie uma faixa florida com floração em todas as estações; reduza a deriva de agrotóxicos.",
  "step_riparian": "Cerque a margem da água e revegete a faixa de proteção antes das chuvas.",
  "step_monitoring": "Fixe pontos de foto e conte espécies mensalmente com o mesmo esforço.",
  "error": "Não foi possível montar a trilha — confira as entradas."
 },
 "es": {
  "title": "Guía de Biodiversidad",
  "subtitle": "Un sendero interpretativo para decisiones prácticas: plantación nativa, corredores, polinizadores, monitoreo.",
  "local": "Local y privado",
  "demoNote": "Los datos de la demo son ficticios",
  "site": "Tu sitio",
  "area": "Área (ha)",
  "nativeCover": "Cobertura nativa (%)",
  "waterDistance": "Distancia al agua (m)",
  "connectivity": "Conectividad con hábitat (%)",
  "pollinators": "Presencia de polinizadores (%)",
  "goal": "Objetivo principal",
  "goal_habitat": "Hábitat para fauna",
  "goal_pollination": "Polinización de cultivos",
  "goal_water": "Protección del agua",
  "guide": "Recorrer el sendero",
  "trail": "Sendero de decisión",
  "priority": "prioridad",
  "effort": "esfuerzo",
  "impact": "impacto",
  "firstStep": "Primer paso",
  "act_native_planting": "Plantación nativa",
  "act_corridor": "Corredor de hábitat",
  "act_pollinators": "Apoyo a polinizadores",
  "act_riparian": "Franja de protección ribereña",
  "act_monitoring": "Rutina de monitoreo",
  "step_native_planting": "Lista especies nativas locales y planta en núcleos mixtos esta temporada de lluvias.",
  "step_corridor": "Mapea la distancia más corta al hábitat cercano y asegura una franja plantada.",
  "step_pollinators": "Siembra una franja florida con floración en cada estación; reduce la deriva de pesticidas.",
  "step_riparian": "Cerca el margen del agua y revegeta la franja de protección antes de las lluvias.",
  "step_monitoring": "Fija puntos de foto y cuenta especies mensualmente con el mismo esfuerzo.",
  "error": "No se pudo armar el sendero — revisa las entradas."
 }
};
const KEY = "ara1031-lang";
let lang = localStorage.getItem(KEY) || "en";
if (!I18N[lang]) lang = "en";
let lastData = null;
const t = k => (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k;
function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.title = "ARA 1031 — " + t("title");
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll("[data-lang]").forEach(b =>
    b.classList.toggle("on", b.dataset.lang === lang));
  if (lastData) render(lastData);
}
document.querySelectorAll("[data-lang]").forEach(b => b.addEventListener("click", () => {
  lang = b.dataset.lang; localStorage.setItem(KEY, lang); applyLang();
}));

const FIELDS=[["areaHa","area",0.1,500,0.1],["nativeCoverPct","nativeCover",0,100,1],
["waterDistanceM","waterDistance",0,3000,10],["connectivityPct","connectivity",0,100,1],
["pollinatorPct","pollinators",0,100,1]];
function buildSliders(vals){
  document.getElementById("sliders").innerHTML=FIELDS.map(([k,lk,mn,mx,st])=>
   `<label>${t(lk)} · <span class="val" id="v-${k}">${vals[k]}</span></label>
    <input type="range" id="f-${k}" min="${mn}" max="${mx}" step="${st}" value="${vals[k]}">`).join("");
  FIELDS.forEach(([k])=>document.getElementById("f-"+k).addEventListener("input",e=>{
    document.getElementById("v-"+k).textContent=e.target.value;}));
  document.getElementById("f-goal").value=vals.goal;
}
function render(d){
  lastData=d;
  if(!document.getElementById("f-areaHa")) buildSliders(d.input);
  document.getElementById("trail").innerHTML=d.actions.map((a,i)=>
   `<article class="stop"><div class="marker">${i+1}</div><div class="card">
     <h2>${t("act_"+a.code)}</h2>
     <div class="bar"><i style="width:${a.priority}%"></i></div>
     <div class="meta"><span class="pill">${t("priority")} ${a.priority}</span>
       <span class="pill">${t("effort")} ${a.effort}</span>
       <span class="pill">${t("impact")} ${a.impact}</span></div>
     <div><strong>${t("firstStep")}:</strong> ${t("step_"+a.code)}</div>
    </div></article>`).join("");
}
async function loadDemo(){ const r=await fetch("/api/demo"); render(await r.json()); }
document.getElementById("go").addEventListener("click",async()=>{
  const body={goal:document.getElementById("f-goal").value};
  FIELDS.forEach(([k])=>body[k]=parseFloat(document.getElementById("f-"+k).value));
  const r=await fetch("/api/orientar",{method:"POST",headers:{"content-type":"application/json"},
    body:JSON.stringify(body)});
  if(!r.ok){document.getElementById("err").textContent=t("error");return;}
  document.getElementById("err").textContent=""; render(await r.json());
});

applyLang();
loadDemo();
</script>
</body>
</html>
"##;
