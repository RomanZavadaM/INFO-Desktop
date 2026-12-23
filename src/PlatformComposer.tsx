import {useEffect,useState} from "react";
import {InfoServerClient,OutputInfo} from "./protocol";

/** Текст для іншої платформи: окремий від Telegram, правиться тут і публікується додатково. */
export interface PlatformDraft{text:string;channel:string;jobId:string;sentKey:string;edited:boolean;limit:number}
export const emptyDraft:PlatformDraft={text:"",channel:"",jobId:"",sentKey:"",edited:false,limit:4000};

const ERRORS=["platform_stopped","unknown_channel","text_empty_or_too_long","telegram_link","unknown_platform"];
const newJobId=()=>`desk-${Date.now().toString(36)}-${Math.random().toString(36).slice(2,10)}`;

export function PlatformComposer({client,platform,itemId,title,html,draft,onDraft,onRefresh,t}:{client:InfoServerClient;platform:OutputInfo;itemId:string|number;title:string;html:string;draft:PlatformDraft;onDraft:(d:Partial<PlatformDraft>)=>void;onRefresh:()=>Promise<void>;t:(k:string)=>string}){
 const[busy,setBusy]=useState(false);const[problem,setProblem]=useState("");
 const job=platform.posts.find(p=>p.id===draft.jobId);
 const say=(e:unknown)=>{const m=e instanceof Error?e.message:String(e);const code=ERRORS.find(c=>m.endsWith(c));setProblem(code?t(`post.err.${code}`):m)};
 async function fromEditor(){
  if(draft.edited&&!window.confirm(t("post.replace_confirm")))return;
  setBusy(true);setProblem("");
  try{const r=await client.renderOutput(itemId,html);onDraft({text:r.text,limit:r.limit,edited:false})}catch(e){say(e)}finally{setBusy(false)}
 }
 useEffect(()=>{if(!draft.text&&!draft.edited)void fromEditor()},[platform.key,itemId]);
 // доки служба не відповіла, перепитуємо її стан
 const waiting=Boolean(draft.jobId)&&(!job||job.state==="queued");
 useEffect(()=>{if(!waiting)return;const id=window.setInterval(()=>{void onRefresh()},10000);const stop=window.setTimeout(()=>window.clearInterval(id),420000);return()=>{window.clearInterval(id);window.clearTimeout(stop)}},[waiting,draft.jobId]);
 async function publish(){
  const channel=platform.channels.find(c=>c.code===draft.channel);
  if(!channel||!window.confirm(`${t("post.confirm")} ${platform.platform} → ${channel.title||channel.code}`))return;
  // той самий текст у той самий канал має той самий номер: повторне натискання не дасть другого допису.
  // Новий номер - лише після відмови або коли людина перевірила канал і допису там немає.
  if(job?.state==="unknown"&&!window.confirm(t("post.confirm_unknown")))return;
  const retry=job?.state==="failed"||job?.state==="unknown";
  const key=`${draft.channel}\n${draft.text}`;
  const id=!retry&&draft.sentKey===key&&draft.jobId?draft.jobId:newJobId();
  onDraft({jobId:id,sentKey:key});
  setBusy(true);setProblem("");
  try{await client.publishOutput({platform:platform.key,id,channel:draft.channel,text:draft.text,item_id:Number(itemId),title});onDraft({edited:false});await onRefresh()}
  catch(e){say(e)}finally{setBusy(false)}
 }
 const tooLong=draft.text.length>draft.limit;
 return <div className="platform-composer">
  <p className="composer-hint">{t("post.hint")}</p>
  {platform.stopped&&<div className="warning-banner">{t("outputs.stopped")}: {platform.stopped}</div>}
  <label>{t("post.channel")}<select value={draft.channel} onChange={e=>onDraft({channel:e.target.value})}><option value="">{t("post.choose")}</option>{platform.channels.map(c=><option key={c.code} value={c.code}>{c.title||c.code}</option>)}</select></label>
  <textarea aria-label={t("post.text")} value={draft.text} rows={12} onChange={e=>onDraft({text:e.target.value,edited:true})}/>
  <small className={tooLong?"over-limit":""}>{draft.text.length} / {draft.limit}</small>
  {problem&&<div className="warning-banner">{problem}</div>}
  {job&&<div className={job.state==="sent"?"notice-banner":"warning-banner"}>{t(`post.state.${job.state}`)}{job.error&&`: ${job.error}`}</div>}
  {draft.jobId&&!job&&!problem&&!busy&&<div className="notice-banner">{t("post.state.queued")}</div>}
  <div className="actions"><button onClick={fromEditor} disabled={busy}>{t("post.from_editor")}</button><button className="publish" onClick={publish} disabled={busy||!draft.channel||!draft.text.trim()||tooLong||Boolean(platform.stopped)}>{t("post.publish")}: {platform.platform}</button></div>
 </div>
}
