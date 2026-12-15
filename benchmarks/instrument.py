from pathlib import Path
go=Path('main.go')
go.write_text(go.read_text().replace('switch {','''switch {
 case r.URL.Path=="/sample":
 http.ServeFile(out,r,"benchmark.mp3")
 case r.URL.Path=="/stats":
 w.Dispatch(func(){w.SetTitle("Bench "+r.URL.Query().Get("data"))})
 out.WriteHeader(204)''',1))
html=Path('index.html')
html.write_text(html.read_text().replace('</script>', '''</script><script>
(async()=>{
 let stalls=0
 function report(data){fetch('/stats?data='+encodeURIComponent(JSON.stringify(data)))}
 try{
 $('offline').click()
 const blob=await (await fetch('/sample')).blob()
 const dt=new DataTransfer()
 dt.items.add(new File([blob],"benchmark.mp3",{type:'audio/mpeg'}))
 $('files').files=dt.files
 await $('files').onchange()
 audio.addEventListener("waiting",()=>stalls++)
 setInterval(()=>report({position:audio.currentTime,paused:audio.paused,decoded:audio.webkitAudioDecodedByteCount||0,stalls,error:audio.error?.message,status:msg.textContent}),250)
 document.addEventListener("keydown",()=>{if(audio.paused)document.querySelector(".row").click()},{once:true})
 audio.addEventListener('timeupdate',()=>{if(audio.currentTime>=65&&!audio.paused)audio.pause()})
 }catch(e){report({failure:String(e)})}
})()
</script>'''))
