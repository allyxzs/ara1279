//! Trilingual page for ARA 1279 (EN default, PT, ES).
//! Hero component: live scenario sliders in old-gold glass dashboard.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1279 — Internal Training Simulator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(950px 520px at 10% -10%,#5c470e,transparent),radial-gradient(820px 520px at 112% 112%,#33270a,transparent),#140f04;color:#f7ead0}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,240,200,.07);border:1px solid rgba(227,185,62,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8d9b0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#8a6d1f,#e3b93e);color:#241a02}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;background:linear-gradient(90deg,#f3d67b,#c9a227);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#d8c491;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(320px,1.35fr) minmax(280px,1fr);gap:18px;margin-top:18px}
@media(max-width:860px){.grid{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,240,200,.06);border:1px solid rgba(227,185,62,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 18px 50px rgba(0,0,0,.35)}
.card h2{margin:0 0 6px;font-size:22px}.hint{color:#cbb98a;font-size:14px;line-height:1.5}
.slider{padding:13px 0;border-bottom:1px solid rgba(227,185,62,.16)}
.slider:last-child{border-bottom:0}
.shead{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;align-items:baseline}
.shead label{font-weight:700;color:#f3e5bd}
.val{font-family:ui-monospace,monospace;font-size:19px;font-weight:800;color:#e3b93e;background:rgba(201,162,39,.14);border:1px solid rgba(227,185,62,.4);border-radius:999px;padding:3px 14px;min-width:92px;text-align:center}
input[type=range]{width:100%;margin:12px 0 2px;appearance:none;-webkit-appearance:none;height:10px;border-radius:99px;background:linear-gradient(90deg,#8a6d1f,#e3b93e);outline:none;cursor:pointer}
input[type=range]::-webkit-slider-thumb{-webkit-appearance:none;width:26px;height:26px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#ffe9a3,#c9a227 70%);border:2px solid #f7ead0;box-shadow:0 0 14px rgba(227,185,62,.8)}
input[type=range]::-moz-range-thumb{width:24px;height:24px;border-radius:50%;background:#e3b93e;border:2px solid #f7ead0;box-shadow:0 0 14px rgba(227,185,62,.8)}
.results{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.big{border-radius:22px;padding:18px;background:rgba(255,240,200,.06);border:1px solid rgba(227,185,62,.3)}
.big.hero{grid-column:span 2;background:linear-gradient(135deg,rgba(138,109,31,.55),rgba(201,162,39,.18));border-color:#c9a227}
.big span{display:block;color:#d8c491;font-size:13px;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.big b{display:block;font-size:clamp(26px,3.4vw,40px);margin-top:6px;color:#fff6dd;overflow-wrap:anywhere}
.big.hero b{font-size:clamp(44px,6vw,68px);color:#ffe9a3;text-shadow:0 0 24px rgba(227,185,62,.45)}
.chip{display:inline-block;margin-top:8px;border-radius:999px;padding:4px 14px;font-weight:800;font-size:13px;border:1px solid}
.chip.strong,.chip.positive{color:#a7e8b0;border-color:#4caf6d;background:rgba(76,175,109,.15)}
.chip.marginal{color:#ffd97a;border-color:#c9a227;background:rgba(201,162,39,.15)}
.chip.negative{color:#ffb3a3;border-color:#e06c4f;background:rgba(224,108,79,.15)}
.bar-row{display:grid;grid-template-columns:minmax(120px,190px) minmax(0,1fr) minmax(84px,auto);gap:12px;align-items:center;margin-top:12px}
@media(max-width:560px){.bar-row{grid-template-columns:minmax(0,1fr) minmax(84px,auto)}.bar-row .bar{grid-column:1/-1;order:3}}
.bar{height:14px;border-radius:99px;background:rgba(255,240,200,.13);overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#8a6d1f,#e3b93e);border-radius:99px;transition:width .18s}
.bar-row output{font-family:ui-monospace,monospace;font-weight:700;text-align:right}
.scenarios{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:14px;margin-top:14px}
.scen{border-radius:22px;padding:18px;background:rgba(255,240,200,.05);border:1px solid rgba(227,185,62,.25)}
.scen.base{border:2px solid #e3b93e;background:linear-gradient(160deg,rgba(201,162,39,.22),rgba(255,240,200,.05))}
.scen h3{margin:0 0 10px}.scen dl{margin:0;display:grid;gap:7px}
.scen dl div{display:flex;flex-wrap:wrap;gap:6px;justify-content:space-between}
.scen dt{color:#cbb98a}.scen dd{margin:0;font-family:ui-monospace,monospace;font-weight:800}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#8a6d1f,#e3b93e);color:#241a02;cursor:pointer;margin-top:14px}
.btn.ghost{background:transparent;color:#e3b93e;border:1px solid #c9a227}
.actions{display:flex;flex-wrap:wrap;gap:12px;align-items:center}
.note{color:#cbb98a;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1279</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="sliders_title"></h2><p class="hint" data-i18n="sliders_hint"></p>
<div id="sliders"></div>
<div class="actions"><button class="btn" id="verify" data-i18n="verify_api"></button>
<button class="btn ghost" id="reset" data-i18n="reset_demo"></button><span id="msg" class="hint"></span></div>
</section>
<section class="card"><h2 data-i18n="results_title"></h2><p class="hint" data-i18n="assumption"></p>
<div class="results">
<div class="big hero"><span data-i18n="roi"></span><b id="r-roi">–</b><span class="chip" id="r-verdict">–</span></div>
<div class="big"><span data-i18n="total_cost"></span><b id="r-total">–</b></div>
<div class="big"><span data-i18n="cost_per_person"></span><b id="r-per">–</b></div>
<div class="big"><span data-i18n="total_benefit"></span><b id="r-benefit">–</b></div>
<div class="big"><span data-i18n="monthly_benefit"></span><b id="r-monthly">–</b></div>
<div class="big"><span data-i18n="net_benefit"></span><b id="r-net">–</b></div>
<div class="big"><span data-i18n="payback"></span><b id="r-payback">–</b></div>
</div>
<h2 style="margin-top:24px" data-i18n="breakdown"></h2><div id="bars"></div>
</section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="scenarios_title"></h2>
<p class="hint" data-i18n="scenarios_hint"></p><div class="scenarios" id="scenarios"></div></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Internal Training Simulator",subtitle:"Old-gold console for training decisions — drag the scenario sliders and watch cost, benefit, ROI and payback recalculate live, privately and offline.",sliders_title:"Scenario sliders",sliders_hint:"Every slider recalculates instantly on this page, mirroring the Rust core. Money values use one generic currency unit of your choice.",participants:"Participants",hours:"Training hours per person",facilitator_rate:"Facilitator cost per hour",materials:"Materials per person",platform:"Platform total cost",participant_hourly:"Average participant cost per hour",gain:"Productivity gain (%)",effect_months:"Effect duration (months)",hours_per_month:"Working hours per month",results_title:"Base scenario results",assumption:"Benefit values the productivity gain over participant time during the effect window; participant training time counts as opportunity cost.",roi:"ROI",total_cost:"Total cost",cost_per_person:"Cost per person",total_benefit:"Estimated benefit",monthly_benefit:"Monthly benefit",net_benefit:"Net benefit",payback:"Payback",months:"months",never:"never",breakdown:"Cost breakdown",facilitator_cost:"Facilitator",materials_cost:"Materials",platform_cost:"Platform",time_cost:"Participant time",scenarios_title:"Conservative · base · optimistic",scenarios_hint:"Conservative — direct costs +15%, gain ×0.6, effect ×0.75. Optimistic — direct costs −10%, gain ×1.4, effect ×1.25. Participant time stays as entered.",conservative:"Conservative",base:"Base",optimistic:"Optimistic",strong:"strong return",positive:"positive return",marginal:"marginal return",negative:"negative return",verify_api:"Verify via local API",reset_demo:"Reset demo values",api_ok:"Local API confirms the same numbers.",api_err:"Local API did not confirm — check the server.",limits:"Honest limits — these are estimates from assumptions you enter, not a forecast. They do not replace professional financial or HR planning; validate gains, costs and effect duration with your finance and people teams before deciding."},
pt:{title:"Simulador de Treinamento Interno",subtitle:"Console em dourado velho para decisões de capacitação — arraste os sliders de cenário e veja custo, benefício, ROI e payback recalcularem ao vivo, com privacidade e offline.",sliders_title:"Sliders de cenário",sliders_hint:"Cada slider recalcula na hora nesta página, espelhando o núcleo Rust. Os valores monetários usam uma unidade genérica da sua escolha.",participants:"Participantes",hours:"Horas de treinamento por pessoa",facilitator_rate:"Custo do facilitador por hora",materials:"Materiais por pessoa",platform:"Custo total da plataforma",participant_hourly:"Custo médio do participante por hora",gain:"Ganho de produtividade (%)",effect_months:"Duração do efeito (meses)",hours_per_month:"Horas de trabalho por mês",results_title:"Resultados do cenário base",assumption:"O benefício valora o ganho de produtividade sobre o tempo dos participantes durante a janela de efeito; o tempo em treinamento conta como custo de oportunidade.",roi:"ROI",total_cost:"Custo total",cost_per_person:"Custo por pessoa",total_benefit:"Benefício estimado",monthly_benefit:"Benefício mensal",net_benefit:"Benefício líquido",payback:"Payback",months:"meses",never:"nunca",breakdown:"Composição do custo",facilitator_cost:"Facilitador",materials_cost:"Materiais",platform_cost:"Plataforma",time_cost:"Tempo dos participantes",scenarios_title:"Conservador · base · otimista",scenarios_hint:"Conservador — custos diretos +15%, ganho ×0,6, efeito ×0,75. Otimista — custos diretos −10%, ganho ×1,4, efeito ×1,25. O tempo dos participantes fica como informado.",conservative:"Conservador",base:"Base",optimistic:"Otimista",strong:"retorno forte",positive:"retorno positivo",marginal:"retorno marginal",negative:"retorno negativo",verify_api:"Conferir via API local",reset_demo:"Restaurar valores da demo",api_ok:"A API local confirma os mesmos números.",api_err:"A API local não confirmou — verifique o servidor.",limits:"Limites honestos — são estimativas a partir de premissas que você informa, não uma previsão. Não substituem planejamento financeiro ou de RH profissional; valide ganhos, custos e duração do efeito com suas equipes de finanças e pessoas antes de decidir."},
es:{title:"Simulador de Capacitación Interna",subtitle:"Consola en dorado viejo para decisiones de capacitación — arrastra los deslizadores de escenario y mira costo, beneficio, ROI y payback recalcularse en vivo, con privacidad y sin conexión.",sliders_title:"Deslizadores de escenario",sliders_hint:"Cada deslizador recalcula al instante en esta página, reflejando el núcleo Rust. Los valores monetarios usan una unidad genérica de tu elección.",participants:"Participantes",hours:"Horas de capacitación por persona",facilitator_rate:"Costo del facilitador por hora",materials:"Materiales por persona",platform:"Costo total de la plataforma",participant_hourly:"Costo medio del participante por hora",gain:"Ganancia de productividad (%)",effect_months:"Duración del efecto (meses)",hours_per_month:"Horas de trabajo por mes",results_title:"Resultados del escenario base",assumption:"El beneficio valora la ganancia de productividad sobre el tiempo de los participantes durante la ventana de efecto; el tiempo en capacitación cuenta como costo de oportunidad.",roi:"ROI",total_cost:"Costo total",cost_per_person:"Costo por persona",total_benefit:"Beneficio estimado",monthly_benefit:"Beneficio mensual",net_benefit:"Beneficio neto",payback:"Payback",months:"meses",never:"nunca",breakdown:"Composición del costo",facilitator_cost:"Facilitador",materials_cost:"Materiales",platform_cost:"Plataforma",time_cost:"Tiempo de los participantes",scenarios_title:"Conservador · base · optimista",scenarios_hint:"Conservador — costos directos +15%, ganancia ×0,6, efecto ×0,75. Optimista — costos directos −10%, ganancia ×1,4, efecto ×1,25. El tiempo de los participantes queda como se ingresó.",conservative:"Conservador",base:"Base",optimistic:"Optimista",strong:"retorno fuerte",positive:"retorno positivo",marginal:"retorno marginal",negative:"retorno negativo",verify_api:"Verificar vía API local",reset_demo:"Restablecer valores de la demo",api_ok:"La API local confirma los mismos números.",api_err:"La API local no confirmó — revisa el servidor.",limits:"Límites honestos — son estimaciones a partir de supuestos que ingresas, no un pronóstico. No sustituyen la planificación financiera o de RR. HH. profesional; valida ganancias, costos y duración del efecto con tus equipos de finanzas y personas antes de decidir."}};
const FIELDS=[
{id:"participants",min:1,max:200,step:1,val:24,money:false},
{id:"hours",min:1,max:80,step:1,val:16,money:false},
{id:"facilitator_rate",min:0,max:600,step:5,val:180,money:true},
{id:"materials",min:0,max:400,step:5,val:45,money:true},
{id:"platform",min:0,max:15000,step:100,val:1200,money:true},
{id:"participant_hourly",min:5,max:200,step:1,val:38,money:true},
{id:"gain",min:0,max:15,step:0.5,val:3,money:false},
{id:"effect_months",min:0,max:36,step:1,val:9,money:false},
{id:"hours_per_month",min:80,max:220,step:5,val:160,money:false}];
let lang=localStorage.getItem("ara1279-lang")||"en"; if(!I18N[lang])lang="en";
const LOC={en:"en-US",pt:"pt-BR",es:"es-ES"};
function money(v){return "$"+new Intl.NumberFormat(LOC[lang],{maximumFractionDigits:0}).format(v);}
function num(v,d){return new Intl.NumberFormat(LOC[lang],{minimumFractionDigits:d,maximumFractionDigits:d}).format(v);}
function buildSliders(){
 document.getElementById("sliders").innerHTML=FIELDS.map(f=>
  '<div class="slider"><div class="shead"><label for="s-'+f.id+'" data-i18n="'+f.id+'"></label>'+
  '<span class="val" id="v-'+f.id+'"></span></div>'+
  '<input type="range" id="s-'+f.id+'" min="'+f.min+'" max="'+f.max+'" step="'+f.step+'" value="'+f.val+'"></div>').join("");
 FIELDS.forEach(f=>document.getElementById("s-"+f.id).addEventListener("input",render));
}
function inputs(){const o={};FIELDS.forEach(f=>o[f.id]=parseFloat(document.getElementById("s-"+f.id).value));return o;}
function r2(v){return Math.round(v*100)/100;}
function variant(s,kind,direct,gainM,effectM){
 const fc=r2(s.hours*s.facilitator_rate*direct), mc=r2(s.participants*s.materials*direct),
 pc=r2(s.platform*direct), tc=r2(s.participants*s.hours*s.participant_hourly);
 const total=r2(fc+mc+pc+tc);
 const monthly=r2(s.participants*s.hours_per_month*s.participant_hourly*(s.gain*gainM)/100);
 const benefit=r2(monthly*s.effect_months*effectM), net=r2(benefit-total);
 const roi=total>0?r2(net/total*100):0;
 return {kind,fc,mc,pc,tc,total,per:r2(total/s.participants),monthly,benefit,net,roi,
  payback:monthly>0?r2(total/monthly):null,
  verdict:roi>=100?"strong":roi>=0?"positive":roi>=-30?"marginal":"negative"};
}
function simulate(s){return [variant(s,"conservative",1.15,0.6,0.75),
 variant(s,"base",1,1,1),variant(s,"optimistic",0.9,1.4,1.25)];}
function paybackText(v,t){return v.payback===null?t.never:num(v.payback,2)+" "+t.months;}
function render(){
 const t=I18N[lang], s=inputs(), vs=simulate(s), b=vs[1];
 FIELDS.forEach(f=>{document.getElementById("v-"+f.id).textContent=
   f.money?money(s[f.id]):(f.id==="gain"?num(s[f.id],1)+"%":num(s[f.id],0));});
 document.getElementById("r-roi").textContent=num(b.roi,1)+"%";
 const chip=document.getElementById("r-verdict");
 chip.textContent=t[b.verdict]; chip.className="chip "+b.verdict;
 document.getElementById("r-total").textContent=money(b.total);
 document.getElementById("r-per").textContent=money(b.per);
 document.getElementById("r-benefit").textContent=money(b.benefit);
 document.getElementById("r-monthly").textContent=money(b.monthly);
 document.getElementById("r-net").textContent=money(b.net);
 document.getElementById("r-payback").textContent=paybackText(b,t);
 const rows=[["facilitator_cost",b.fc],["materials_cost",b.mc],["platform_cost",b.pc],["time_cost",b.tc]];
 const max=Math.max(1,...rows.map(r=>r[1]));
 document.getElementById("bars").innerHTML=rows.map(r=>
  '<div class="bar-row"><span>'+t[r[0]]+'</span><div class="bar"><i style="width:'+(r[1]/max*100)+'%"></i></div><output>'+money(r[1])+'</output></div>').join("");
 document.getElementById("scenarios").innerHTML=vs.map(v=>
  '<article class="scen'+(v.kind==="base"?" base":"")+'"><h3>'+t[v.kind]+'</h3><dl>'+
  '<div><dt>'+t.total_cost+'</dt><dd>'+money(v.total)+'</dd></div>'+
  '<div><dt>'+t.cost_per_person+'</dt><dd>'+money(v.per)+'</dd></div>'+
  '<div><dt>'+t.total_benefit+'</dt><dd>'+money(v.benefit)+'</dd></div>'+
  '<div><dt>'+t.net_benefit+'</dt><dd>'+money(v.net)+'</dd></div>'+
  '<div><dt>'+t.roi+'</dt><dd>'+num(v.roi,1)+'%</dd></div>'+
  '<div><dt>'+t.payback+'</dt><dd>'+paybackText(v,t)+'</dd></div>'+
  '</dl><span class="chip '+v.verdict+'">'+t[v.verdict]+'</span></article>').join("");
}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title="ARA 1279 — "+I18N[lang].title;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;
 localStorage.setItem("ara1279-lang",lang);apply();});
document.getElementById("reset").onclick=()=>{FIELDS.forEach(f=>
 document.getElementById("s-"+f.id).value=f.val);render();};
document.getElementById("verify").onclick=async()=>{
 const s=inputs(), b=simulate(s)[1];
 const payload={name:"Training program",participants:s.participants,hours:s.hours,
  facilitator_rate:s.facilitator_rate,materials_per_person:s.materials,
  platform_total:s.platform,participant_hourly:s.participant_hourly,
  productivity_gain_pct:s.gain,effect_months:s.effect_months,hours_per_month:s.hours_per_month};
 try{const r=await fetch("/api/simulate",{method:"POST",
   headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)});
  if(!r.ok)throw 0; const d=await r.json();
  const ok=Math.abs(d.base.total_cost-b.total)<0.01&&Math.abs(d.base.roi_pct-b.roi)<0.01;
  document.getElementById("msg").textContent=ok?I18N[lang].api_ok:I18N[lang].api_err;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].api_err;}};
buildSliders();apply();
</script></body></html>
"#;
