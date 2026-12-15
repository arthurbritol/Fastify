from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=None if __import__('os').environ.get('GITHUB_ACTIONS') else '/usr/bin/chromium',args=['--no-sandbox'])
 p=b.new_page(viewport=dict(width=1090,height=820))
 p.set_default_timeout(5000)
 p.goto('http://127.0.0.1:43821')
 p.evaluate("sessionStorage.refresh='test'")
 p.route('https://accounts.spotify.com/api/token',lambda r:r.fulfill(json={'access_token':'fake','expires_in':3600}))
 p.route('https://sdk.scdn.co/**',lambda r:r.fulfill(content_type='application/javascript',body="""window.Spotify={Player:class {addListener(k,f){this[k]=f} connect(){this.ready({device_id:'mock'});return true} activateElement(){}}};onSpotifyWebPlaybackSDKReady()"""))
 tracks=[dict(name=name,uri='spotify:track:'+str(i),id=str(i),artists=[dict(name=artist)],is_playable=i!=2,restrictions={'reason':'market'} if i==2 else {}) for i,(name,artist) in enumerate([('Maré baixa','Lia do Vale'),('Maré alta','Clube Lunar'),('Maré • Ao vivo','Brisa Sul'),('Entre marés','Rosa Azul'),('Maré de verão','Ilha Norte'),('Maré cheia','Luar'),('Maré mansa','Duo Horizonte')])]
 p.route('https://api.spotify.com/**',lambda r:r.fulfill(json={'tracks':{'items':tracks}} if 'search?' in r.request.url else {'items':[]}))
 p.reload()
 p.wait_for_selector('#search input')
 p.fill('#search input','Maré')
 p.click('#search button')
 p.wait_for_selector('.card')
 assert p.evaluate("typeof window.Spotify")=="undefined"
 p.screenshot(path='busca.png',full_page=True)
 with p.expect_request('**/play?device_id=mock') as req:p.click('.row')
 assert req.value.post_data_json['uris']==[t['uri'] for t in tracks if t['is_playable']]
 p.evaluate('x=>player.player_state_changed({paused:false,position:86000,duration:221000,track_window:{current_track:x}})',tracks[0])
 p.screenshot(path='tocando.png',full_page=True)
 p.click('.card:nth-child(3) .row')
 p.wait_for_selector('#spots button')
 p.screenshot(path='versoes.png',full_page=True)
 p.click("#mix")
 assert p.locator("#titleText").inner_text()=="Maré baixa"
 assert p.locator("#play").is_visible()
 b.close()
