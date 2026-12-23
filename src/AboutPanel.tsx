import license from "../LICENSE.md?raw";
import notices from "../THIRD_PARTY_NOTICES.md?raw";
import pkg from "../package.json";
import {Handshake} from "./protocol";

const HELP=["connect","queue","edit","publish","platforms","settings","console","key"];
const REPOSITORY="https://github.com/RomanZavadaM/INFO-Desktop";

/** «Про програму»: версія, права й коротка довідка. Працює й без з'єднання з сервером. */
export function AboutPanel({hello,t}:{hello:Handshake|null;t:(k:string)=>string}){
 return <section className="settings-panel about-panel">
  <h2>{t("about.title")}</h2>
  <p><strong>INFO Desktop {pkg.version}</strong></p>
  <p>{t("about.summary")}</p>
  <p>Copyright © 2026 Roman Zavada (Роман Завада). All rights reserved.</p>
  <p className="selectable">{REPOSITORY}</p>
  <p>{hello?`${t("about.server")}: ${[hello.instance_name??hello.server_name,hello.server_version,hello.protocol].filter(Boolean).join(" · ")}`:t("about.offline")}</p>
  <h3>{t("about.help")}</h3>
  {HELP.map(k=><details key={k}><summary>{t(`help.${k}.title`)}</summary><p>{t(`help.${k}.text`).replace(/\{([a-z_.]+)\}/g,(_,label)=>t(label))}</p></details>)}
  <h3>{t("about.license")}</h3>
  <p>{t("about.license_note")}</p>
  <details><summary>LICENSE.md</summary><pre>{license}</pre></details>
  <details><summary>THIRD_PARTY_NOTICES.md</summary><pre>{notices}</pre></details>
 </section>
}
