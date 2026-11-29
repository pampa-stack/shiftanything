import json, subprocess, sys, time
topics = "tauri electron electron-app desktop-app desktop qt qt5 qt6 gtk gtk4 wxwidgets windows windows-app windows-desktop dotnet wpf winui avalonia maui cross-platform gui editor video-editor audio music-player pdf note-taking markdown terminal database-client git-client screenshot screen-recorder file-manager image-editor password-manager chat vpn torrent download-manager media-player ide text-editor productivity open-source-app utility tool launcher clipboard-manager ebook-reader photo-editor 3d cad flutter compose-multiplatform kotlin-multiplatform rust-gui egui iced slint imgui sdl2 pyqt pyside python-gui electron-builder wix msi installer".split()
seen = {}
n = 0
for t in topics:
    for page in (1, 2, 3):
        r = subprocess.run(['gh','api','-X','GET','search/repositories','-f',f'q=topic:{t} stars:>1000 archived:false pushed:>2026-03-01','-f','sort=stars','-f','per_page=100','-f',f'page={page}'],capture_output=True,text=True)
        n += 1
        if r.returncode:
            print('ERR', t, page, r.stderr[:100], file=sys.stderr); time.sleep(20); break
        items = json.loads(r.stdout).get('items', [])
        for i in items: seen[i['full_name']] = (i['stargazers_count'], i.get('license') and i['license'].get('spdx_id'), i.get('language'))
        if len(items) < 100: break
        time.sleep(2.2)
    time.sleep(2.2)
json.dump(seen, open(sys.argv[1], 'w'))
print(len(seen), 'repos', n, 'calls')
