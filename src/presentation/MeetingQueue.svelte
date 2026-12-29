<script lang="ts">
  import type { Slide } from "../types/generated/Slide";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { Messages } from "./locale";
  let {deck,text,selected,live,available,select,openPreview,edit}:{
    deck:Slide[]; text:Messages; selected?:number; live?:number; available:boolean;
    select:(id:number)=>void; openPreview:(id:number)=>void; edit:(edit:QueueEdit)=>void;
  }=$props();
  const groups=$derived.by(()=>{
    const result:Slide[][]=[];
    for(const slide of deck) {
      if(result.at(-1)?.[0].entry!==slide.entry) result.push([]);
      result.at(-1)!.push(slide);
    }
    return result.map(group=>{
      const chosen=group.find(s=>s.id===selected);
      const preview = chosen ?? group.find(s=>!s.omitted) ?? group[0];
      return {group,first:group[0],current:group.find(s=>s.id===live),chosen,preview};
    });
  });
  let drag:{id:number;whole:boolean}|undefined;
  let targetEntry = $state<number>();
  function reorder(id:number,target:number,whole:boolean) {
    if(id!==target) edit({kind:"move",id,target,whole});
  }
  function grab(e:DragEvent,id:number,whole:boolean) {
    e.stopPropagation();
    e.dataTransfer?.setData("text/plain",String(id));
    drag={id,whole};
  }
  function drop(e:DragEvent,target:number,whole:boolean) {
    if(!drag||drag.whole!==whole)return;
    e.preventDefault();e.stopPropagation();
    reorder(drag.id,target,whole);
    drag=undefined;
    targetEntry=undefined;
  }
</script>
{#snippet arrows(id:number,prev:number|undefined,next:number|undefined,whole:boolean)}
  <button disabled={!available||!prev} aria-label={text.earlier} onclick={()=>prev&&reorder(id,prev,whole)}>↑</button>
  <button disabled={!available||!next} aria-label={text.later} onclick={()=>next&&reorder(id,next,whole)}>↓</button>
{/snippet}
{#if !groups.length}<small>{text.emptyQueue}</small>{/if}
<ol>
  {#each groups as {group,first,current,chosen,preview},i (first.entry)}
    <li class={{current:!!current, target:targetEntry===first.entry}}
      ondragover={e=>{if(drag?.whole){e.preventDefault();targetEntry=first.entry;}}}
      ondrop={e=>drop(e,first.id,true)}>
      <div role="group" draggable="true" ondragstart={e=>grab(e,first.id,true)} ondragend={()=>{drag=undefined;targetEntry=undefined;}}>
        <button class="name" aria-pressed={!!chosen} onclick={()=>select(preview.id)}>⠿ {i+1}. {first.name}</button>
        <button class="preview" aria-label={`${text.showPreview}: ${first.name}`}
          onclick={()=>openPreview(preview.id)}>{text.showPreview}</button>
        {@render arrows(first.id,groups[i-1]?.first.id,groups[i+1]?.first.id,true)}
        <button disabled={!available} aria-label={`${text.remove}: ${first.name}`}
          onclick={()=>edit({kind:"remove",entry:first.entry})}>{text.remove}</button>
      </div>
      {#if current}<small>{text.currentSlide}: {current.title}</small>{/if}
      {#if chosen}
        <ol>
          {#each group as part,j (part.id)}
            <li draggable="true" ondragstart={e=>grab(e,part.id,false)} ondragend={()=>drag=undefined}
                ondragover={e=>e.preventDefault()} ondrop={e=>drop(e,part.id,false)}>
              <div>
                <button class="name" aria-pressed={part.id===selected} onclick={()=>select(part.id)}>
                  {j+1}. {part.text.split("\n")[0].slice(0,40)}
                </button>
                {@render arrows(part.id,group[j-1]?.id,group[j+1]?.id,false)}
                <button disabled={!available} onclick={()=>edit({kind:"repeat",id:part.id})}>+ {text.repeat}</button>
                <button disabled={!available} onclick={()=>edit({kind:"omit",id:part.id})}>{part.omitted?text.include:text.omit}</button>
              </div>
            </li>
          {/each}
        </ol>
      {/if}
    </li>
  {/each}
</ol>
<style>
  ol { padding:0; margin:0; list-style:none; }
  ol ol { padding-left:.65em; font-size:.86em; }
  li { margin:.3em 0; padding:.22em; border-left:2px solid var(--panel-border); }
  .current { border-color:var(--live); }
  .target { outline:2px solid var(--accent); }
  small { color:var(--live); }
  div { display:flex; flex-wrap:wrap; gap:.3em; align-items:center; cursor:grab; }
  .name { flex:1 1 7em; text-align:left; }
  div .preview { border-color:var(--accent-border); color:var(--accent); }
</style>
