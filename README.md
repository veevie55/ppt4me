<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.deckcraft.png" width="128" height="128" alt="ไอคอน ppt4Me รูปจอนำเสนอพร้อมกราฟแท่งบนพื้นสีส้ม">
</p>

<h1 align="center">ppt4Me (Based on DeckCraft)</h1>

<p align="center">
  <b>โปรแกรมโอเพนซอร์สสำหรับออกแบบสไลด์และนำเสนอ พัฒนาด้วย Rust</b>
</p>

<p align="center">
  ออกแบบสไลด์ด้วยธีม เค้าโครง รูปร่าง รูปภาพ ตาราง กราฟ การเปลี่ยนสไลด์ และภาพเคลื่อนไหว
  เปิดและบันทึกไฟล์ .pptx หรือนำเข้าไฟล์ PowerPoint 97–2003
  ใช้ได้เฉพาะบน Linux และเบราว์เซอร์ 
  เนื่องจาก Windows และ macOS มีค่าบริการใบรับรองความปลอดภัยโปรแกรม (Code Signing Certificates)
</p>

<p align="center">
  <img alt="สถานะการพัฒนา อัลฟา" src="https://img.shields.io/badge/status-alpha-f26b1d?style=flat-square">
  <img alt="สัญญาอนุญาต MIT หรือ Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square">
  <img alt="พัฒนาด้วย Rust" src="https://img.shields.io/badge/written%20in-Rust-b7410e?style=flat-square">
  <br>
  <a href="https://sonarcloud.io/project/overview?id=storytold_deckcraft"><img alt="ตรวจสอบโค้ด DeckCraft ด้วย SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&amp;logo=sonarqubecloud&amp;logoColor=white"></a>
  <a href="https://coderabbit.ai"><img alt="ตรวจทาน DeckCraft ด้วย CodeRabbit" src="https://img.shields.io/coderabbit/prs/github/storytold/deckcraft?style=flat-square&amp;label=Reviewed%20by%20CodeRabbit&amp;logo=coderabbit"></a>
</p>

<p align="center">
  <a href="https://veevie55.github.io/ppt4me/"><b>เปิด ppt4Me ในเบราว์เซอร์</b></a> ·
  <a href="https://github.com/veevie55/ppt4me/releases/latest"><b>ดาวน์โหลดรุ่นล่าสุด</b></a> ·
  <a href="https://getartcraft.com/apps/deckcraft">DeckCraft ต้นทาง</a> ·
  <a href="https://discord.gg/artcraft">ชุมชน ArtCraft</a>
</p>

- [ฟีเจอร์](#what-works-today)
- [ภาพรวมการทำงาน](#how-ppt4me-works)
- [เริ่มใช้งาน](#getting-started)
- [ระบบอัตโนมัติ](#agents-cli-and-mcp)
- [แผนการพัฒนา](#roadmap)
- [ดาวน์โหลด](#downloads)
- [เครื่องมือสร้างสรรค์ของ ArtCraft](#the-crafting-apps)
- [สัญญาอนุญาตและเครดิต](#license-and-credits)

![หน้าต่างตัวแก้ไข ppt4Me บน Linux แสดงแถบเครื่องมือ รายการสไลด์ และสไลด์ตัวอย่าง](assets/readme/editor-sample.jpg)

*หน้าต่างตัวแก้ไขจาก Linux build ของ v1.0.0 ขณะเปิดชุดสไลด์ตัวอย่างในแอป*

<a name="what-works-today"></a>

## ฟีเจอร์

ppt4Me อยู่ในระยะอัลฟา ฟีเจอร์ที่มีในโค้ดปัจจุบันได้แก่

![อินโฟกราฟิก 9 ฟีเจอร์ของ ppt4Me: จัดโครงสร้างสไลด์ วาดและจัดรูปแบบ เขียนข้อความ ภาษาไทย สื่อและข้อมูล นำเสนอ เปิดบันทึกและส่งออก ระบบอัตโนมัติ และเปิดพร้อมบันทึกไฟล์แชร์บนคลาวด์](assets/readme/ppt4me-features.svg)

<details>
<summary><b>ดูรายละเอียดฟีเจอร์ทั้ง 9 หมวด</b></summary>

| งาน | สิ่งที่ทำได้ |
|---|---|
| จัดโครงสร้างงานนำเสนอ | แม่แบบสไลด์ เค้าโครง 11 แบบพร้อมตำแหน่งและรูปแบบที่สืบทอดได้ ธีม 8 แบบ ชุดสีและฟอนต์ หมวดสไลด์ บันทึกย่อ ความคิดเห็น หัวกระดาษ ท้ายกระดาษ และขนาดสไลด์กำหนดเอง |
| วาดและจัดรูปแบบ | รูปร่างสำเร็จมากกว่า 150 แบบพร้อมจุดปรับแต่ง เส้นเชื่อมยึดกับรูปร่าง วาดอิสระ เส้นโค้ง และเครื่องมือรวม แยก ตัดส่วนทับซ้อน หรือลบรูปร่าง รองรับไล่สี ลวดลาย ภาพเติม เส้นประ หัวลูกศร เงา แสงเรือง ขอบนุ่ม และภาพสะท้อน |
| เขียนข้อความ | แก้ไขข้อความบนสไลด์ ปรับฟอนต์และย่อหน้า ใช้รายการหัวข้อย่อยหรือลำดับเลข จัดคอลัมน์ ปรับขนาดอัตโนมัติ ใช้ข้อความแนวตั้ง ฟิลด์ และไฮเปอร์ลิงก์ |
| ทำงานกับภาษาไทย | มีคำแปลส่วนติดต่อภาษาไทย รองรับฟอนต์สำรองสำหรับอักษรไทยและการจัดข้อความแบบกระจายอักษรไทย |
| เพิ่มสื่อและข้อมูล | ครอบตัดและปรับภาพ ใช้ตารางพร้อมสไตล์ กราฟ และ SmartArt เบื้องต้น รองรับเสียง MP3, AAC, FLAC, ALAC, Ogg, Opus, WAV, AIFF และวิดีโอ H.264, HEVC, VP9, AV1 |
| นำเสนอ | สไลด์เต็มจอ มุมมองผู้นำเสนอ ปากกา ซ้อมจับเวลา และเล่นสื่อ รองรับการเปลี่ยนสไลด์แบบ Morph และภาพเคลื่อนไหวแบบเข้า เน้น ออก เคลื่อนตามเส้นทาง หรือแสดงทีละย่อหน้า |
| เปิด บันทึก และส่งออก | เปิดและบันทึก `.deckcraft` กับ `.pptx` นำเข้า `.ppt`, `.pot`, `.pps` จาก PowerPoint 97–2003 และบันทึกเป็นไฟล์ใหม่ ส่งออก PDF ที่เลือกข้อความได้ทั้งแบบสไลด์ หน้าบันทึกย่อ หรือเอกสารประกอบ รวมถึง PNG, JPEG, GIF เคลื่อนไหว และโครงร่างข้อความ กู้คืนงานที่ยังไม่ได้บันทึกด้วย AutoRecover |
| ทำงานอัตโนมัติ | คลังคำสั่งกว่า 200 รายการ รองรับการเลิกทำสำหรับคำสั่งแก้ไข เรียกใช้ได้ผ่าน CLI, ช่องควบคุม JSON และ MCP |
| เปิดไฟล์จากคลาวด์ | เปิดงานนำเสนอจากลิงก์แชร์ Google Drive และ OneDrive ผ่าน File › Open แก้ไขแล้วกดบันทึกกลับทับไฟล์ PowerPoint ต้นทางได้เมื่อลิงก์ให้สิทธิ์แก้ไขและยืนยันตัวตนผ่าน OAuth ส่วน Google Slides แบบ native เปิดมาแก้ไขได้ แต่ต้องใช้ Save As เพื่อบันทึกเป็นไฟล์ใหม่ |

</details>

การบันทึกกลับใช้ OAuth client ID ที่ตั้งค่าใน Preferences โดยเพิ่มสิทธิ์ Google Drive scope หรือสิทธิ์แบบ delegated `Files.ReadWrite.All` ของ Microsoft Graph ผู้ใช้ที่ลงชื่อเข้าใช้ต้องมีสิทธิ์แก้ไขไฟล์จากลิงก์แชร์ รองรับไฟล์ PowerPoint `.pptx` ส่วน Google Slides แบบ native ให้ใช้ Save As เพื่อบันทึกเป็นไฟล์ใหม่

![สไลด์ตัวอย่างสี่หน้าที่เรนเดอร์จาก ppt4Me แสดงตัวอย่างการจัดหน้าและองค์ประกอบสไลด์](assets/readme/sample-slides.jpg)

*ส่วนหนึ่งจากชุดตัวอย่าง 8 สไลด์ที่เรนเดอร์เป็น PNG ด้วย `deckcraft-cli render --sample --all --scale 1`*

<a name="how-ppt4me-works"></a>

## ภาพรวมการทำงาน

![แผนภาพการทำงานของ ppt4Me ตั้งแต่แอปเดสก์ท็อป เว็บ CLI และ MCP เปิดไฟล์จากเครื่องหรือลิงก์แชร์ จนถึงแก้ไข เรนเดอร์ ส่งออก หรือบันทึกกลับไปยังคลาวด์เมื่อมีสิทธิ์](assets/readme/workflow-th.svg)

1. เดสก์ท็อปและเว็บใช้ตัวแก้ไข egui ร่วมกัน ส่วน CLI และ MCP เรียกใช้คำสั่งที่มีรหัสเดียวกันผ่านเอนจิน [เดสก์ท็อป](apps/deckcraft) · [เว็บ](apps/deckcraft-web) · [ตัวแก้ไข](crates/ui-egui) · [CLI](apps/deckcraft-cli) · [MCP](crates/mcp)
2. เมื่อเปิดไฟล์ เอนจินตรวจชนิดไฟล์และแปลงข้อมูลเป็นโมเดล `Presentation` ในหน่วยความจำ ตัวจัดการ `Session` ประมวลผลคำสั่งและเก็บประวัติการแก้ไข [เอนจิน](crates/engine/src/lib.rs) · [คำสั่งไฟล์](crates/engine/src/cmd/file.rs) · [โมเดลเอกสาร](crates/model)
3. โมเดลเดียวกันใช้สร้างภาพบนหน้าจอ เล่นการเปลี่ยนสไลด์หรือภาพเคลื่อนไหว และบันทึกหรือส่งออกตามรูปแบบที่เลือก [เรนเดอร์](crates/render) · [ภาพเคลื่อนไหว](crates/anim) · [PDF](crates/pdf)

เดสก์ท็อปรันเป็นโปรแกรมเนทีฟ ส่วนเว็บคอมไพล์เป็น WebAssembly และแสดงผลด้วย WebGPU หรือ WebGL2 [คู่มือโฮสต์เว็บ](packaging/web/README.md)

<a name="getting-started"></a>

## เริ่มใช้งาน

เปิดเว็บแอปได้ทันทีจากลิงก์ด้านบน หรือใช้ Rust 1.95 ขึ้นไปเพื่อ build และเรนเดอร์สไลด์ตัวอย่างจากซอร์ส

```sh
git clone https://github.com/veevie55/ppt4me.git
cd ppt4me
cargo run --locked --release -p deckcraft-cli -- render --sample --all --scale 1 out/
```

สั่งเปิดตัวแก้ไขพร้อมชุดสไลด์ตัวอย่างจากเทอร์มินัลในเซสชันกราฟิก

```sh
cargo run --locked -p deckcraft -- --sample
```

บน Linux การ build รุ่นเดสก์ท็อปต้องมีเฮดเดอร์ ALSA สำหรับเสียงในโหมดนำเสนอ ใช้ `libasound2-dev` บน Debian/Ubuntu, `alsa-lib-devel` บน Fedora หรือ `alsa-lib` บน Arch หากขาดเฮดเดอร์ การ build จะหยุดที่ `alsa-sys`

หากวาง repo ฟอนต์ `craft-fonts` ไว้ที่ `../craft-fonts` โปรแกรมจะนำฟอนต์จาก repo นั้นมาใช้ระหว่าง build โดยอัตโนมัติ การ build ทั่วไปใช้ฟอนต์ของระบบได้ [craft-fonts](https://github.com/storytold/craft-fonts)

การส่งออก PDF ใช้ตัวเขียนร่วม `craft-pdf` โดยปิดฟีเจอร์นำเข้า [ข้อกำหนดและวิธีทดสอบ PDF](crates/pdf/README.md)

ผู้ใช้ Gentoo สามารถติดตั้งแพ็กเกจ `app-office/deckcraft-bin` ที่ชุมชนดูแลได้ [::snakebyte overlay](https://github.com/switch87/snakebyte-overlay)

```sh
eselect repository add snakebyte git https://github.com/switch87/snakebyte-overlay.git
emaint sync -r snakebyte
echo 'app-office/deckcraft-bin ~amd64' >> /etc/portage/package.accept_keywords/deckcraft
emerge --ask app-office/deckcraft-bin
```

### บันทึกการทำงาน

เดสก์ท็อปเขียน log ทั้งในเทอร์มินัลและ `logs/deckcraft.log` ในโฟลเดอร์การตั้งค่าเดียวกับ `ui.json` และ `prefs.json`

| ระบบ | โฟลเดอร์ log |
|---|---|
| Linux | `~/.config/deckcraft/logs/` หรือ `$XDG_CONFIG_HOME/deckcraft/logs/` |
| macOS | `~/Library/Application Support/DeckCraft/logs/` |
| Windows | `%APPDATA%\DeckCraft\logs\` |

แนบไฟล์นี้เมื่อแจ้งปัญหาเกี่ยวกับแอปปิดกะทันหัน การกู้คืนงานล้มเหลว ส่วนที่ข้ามระหว่างนำเข้า หรือเสียงไม่ออก เมื่อเปิดแอปอีกครั้ง โปรแกรมจะหมุน log เก่าไปเป็น `deckcraft.1.log` และ `deckcraft.2.log` ไฟล์หนึ่งจำกัดขนาด 16 MiB คำสั่ง `--version` เปิดดูเวอร์ชันโดยไม่สร้างไฟล์ log

ค่าเริ่มต้นของ `RUST_LOG` คือ `info` สำหรับ crate ของ DeckCraft และ `warn` สำหรับส่วนอื่น ตัวอย่างการตั้งค่าคือ `RUST_LOG=debug`, `RUST_LOG=warn,deckcraft_pptx=trace` และ `RUST_LOG=info,wgpu_core=warn` ใช้ `deckcraft*=debug` เพื่อจับทุก target ที่ขึ้นต้นด้วย `deckcraft` แอปเว็บเขียน log ในคอนโซลของเบราว์เซอร์ และ callback เสียงแบบเรียลไทม์ไม่เขียน log [จุดเริ่มต้นของตัวบันทึกเดสก์ท็อป](apps/deckcraft/src/main.rs)

<a name="agents-cli-and-mcp"></a>

## ระบบอัตโนมัติ

คำสั่งของตัวแก้ไขมีรหัสคงที่ ใช้รหัสเดียวกันได้ในสคริปต์ CLI และ MCP

```sh
deckcraft-cli commands format.
deckcraft-cli run --sample --cmd 'slide.new={"layout":"titleOnly","title":"Hello"}' --save hello.deckcraft
deckcraft-cli mcp
deckcraft-cli mcp --connect 7990 --control-token-file PATH
deckcraft-cli mcp --automation-read-root DIR --automation-write-root DIR
```

`mcp` เริ่มเซิร์ฟเวอร์ผ่าน stdio แบบไม่เปิดหน้าต่าง ใช้ `--connect` พร้อมไฟล์โทเคนเพื่อควบคุมแอปที่เปิดอยู่ หรือกำหนดโฟลเดอร์ที่อนุญาตให้อ่านและเขียนสำหรับงานแบบ headless ด้วย `--automation-read-root` และ `--automation-write-root`

<a name="roadmap"></a>

## แผนการพัฒนา

DeckCraft ต้นทางยังอยู่ในระยะ **อัลฟา** เอกสารต้นทางประเมินความครอบคลุมไว้ที่ **84%** ของฟีเจอร์ที่ติดตาม และ **92%** สำหรับฟีเจอร์หลักที่วัดผลแล้ว ความพร้อมสำหรับงานจริงโดยรวมอยู่ที่ประมาณ **55%**

### รุ่น Nightly

DeckCraft ต้นทางออกแบบช่องทาง **DeckCraft Nightly** สำหรับ ArtCraft Launcher แยก ID โปรแกรม ชื่อแพ็กเกจ โฟลเดอร์ข้อมูล รายการบนแถบงาน และคลาสหน้าต่างจากรุ่นปกติ การตั้งค่า ไฟล์กู้คืน log พจนานุกรม และสถานะหน้าต่างจึงใช้ข้อมูลคนละชุด Launcher เรียกแอปด้วย `--launch-profile nightly-v1 --profile-root <dir> -- <files>` และเป็นผู้จัดการการอัปเดต

บน Linux ไฟล์ `.tar.gz` ใช้ `packaging/linux/nightly-launch.sh` ที่สร้างจากเทมเพลต `scripts/nightly-launcher.sh.in` ของ `craft-common-actions` ตัวเรียก `deckcraft` จะเปิด `deckcraft-bin` ในโปรไฟล์ Nightly ส่วน AppImage, DEB, RPM, Flatpak และ Arch ใช้ตัวเรียกของแพ็กเกจกับโฟลเดอร์โปรไฟล์แยกต่างหาก

สคริปต์แพ็กเกจอยู่ใน `packaging/nightly-common.sh` และ `packaging/{linux,macos,windows}/nightly*` ค่า `DECKCRAFT_BUILD_CHANNEL=nightly-v1` เลือกไอคอนประจำช่องทาง Nightly โค้ดของช่องทางนี้เป็นส่วนหนึ่งของต้นทาง และรุ่นเผยแพร่ของ ppt4Me ใช้ workflow แยก [รายละเอียดไอคอน Nightly](assets/app-icon/nightly-provenance.json)

<a name="downloads"></a>

## ดาวน์โหลด

เลือกไฟล์จาก release ที่ต้องการ เพราะแต่ละรุ่นสร้างแพ็กเกจตามเป้าหมายที่เลือกใน workflow ตารางต่อไปนี้แสดงรูปแบบชื่อไฟล์ที่โปรเจกต์ใช้ โดย `<ver>` คือเลขรุ่น ตรวจสอบ SHA‑256 ของไฟล์ที่ดาวน์โหลดด้วย `SHA256SUMS.txt` ใน release [รุ่นล่าสุด](https://github.com/veevie55/ppt4me/releases/latest) · [ทุกรุ่น](https://github.com/veevie55/ppt4me/releases)

### Windows

| สถาปัตยกรรม | ตัวติดตั้ง | รุ่นพกพา |
|---|---|---|
| x64 (Intel/AMD 64 บิต) | `ppt4me-<ver>-windows-x64.msi` | `ppt4me-<ver>-windows-x64-portable.zip` |
| ARM64 (เช่น Snapdragon) | `ppt4me-<ver>-windows-arm64.msi` | `ppt4me-<ver>-windows-arm64-portable.zip` |
| x86 (32 บิต) | `ppt4me-<ver>-windows-x86.msi` | `ppt4me-<ver>-windows-x86-portable.zip` |

การลงลายเซ็นขึ้นกับกระบวนการสร้างแพ็กเกจของ release นั้น หากแอปเปิดแล้วปิดทันทีบน Windows ให้ลองเปลี่ยน backend จาก DirectX 12 เป็น Vulkan ใน PowerShell

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\deckcraft.exe
Remove-Item Env:WGPU_BACKEND
```

ไดรเวอร์ OpenGL บางตัว เช่น `atio6axx.dll` ของ AMD อาจปิดแอปก่อนแสดงหน้าต่างเมื่อกำหนด `WGPU_BACKEND=gl` สำหรับ DirectX 12 โปรแกรมใช้ FXC ที่มีใน Windows อยู่แล้ว หากต้องการทดสอบ DXC ให้ตั้ง `WGPU_DX12_COMPILER` เป็น `dxc` หรือ `auto`

### macOS

| รายการ | ชื่อไฟล์ |
|---|---|
| แอป Universal สำหรับ Apple silicon และ Intel | `ppt4me-<ver>-macos-universal.dmg` |
| CLI แบบ Universal | `ppt4me-cli-<ver>-macos-universal.zip` |

ต้นทางรองรับการลงลายเซ็นและ notarization สำหรับแพ็กเกจ macOS

### Linux

| รูปแบบ | x86_64 | aarch64 (ARM64) |
|---|---|---|
| AppImage | `ppt4me-<ver>-linux-x86_64.AppImage` | `ppt4me-<ver>-linux-aarch64.AppImage` |
| Flatpak | `ppt4me-<ver>-linux-x86_64.flatpak` | `ppt4me-<ver>-linux-aarch64.flatpak` |
| Debian/Ubuntu | `ppt4me-<ver>-linux-x86_64.deb` | `ppt4me-<ver>-linux-aarch64.deb` |
| Fedora/RHEL/openSUSE | `ppt4me-<ver>-linux-x86_64.rpm` | `ppt4me-<ver>-linux-aarch64.rpm` |
| Tarball | `ppt4me-<ver>-linux-x86_64.tar.gz` | `ppt4me-<ver>-linux-aarch64.tar.gz` |

AppImage ใช้ไฟล์ `.zsync` กับ AppImageUpdate ได้ และ Flatpak ติดตั้งด้วย `flatpak install --user <file>` เป้าหมาย RISC‑V 64 ใช้ tarball `ppt4me-<ver>-linux-riscv64.tar.gz` ที่ต้องมี glibc 2.39 ขึ้นไป [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate)

ไลบรารีระบบหน้าต่าง GPU และกล่องเลือกไฟล์จะถูกโหลดระหว่างรันผ่าน `x11-dl`, `xkbcommon-dl`, `ash`, `glutin` และ `rfd` ผลจาก `ldd` จึงแสดงได้เพียงส่วนที่ลิงก์โดยตรง เช่น `libasound.so.2` สำหรับเสียงของตัวแก้ไข CLI ทำงานได้โดยไม่ต้องใช้จอหรือเสียง ตัวติดตั้ง DEB และ RPM ระบุไลบรารีเหล่านี้ไว้ ส่วนการแตก tarball ต้องเตรียมเอง [รายการ dependency](packaging/linux/nfpm.yaml)

ตัวอย่างชื่อแพ็กเกจบน Alpine v3.22 สำหรับผู้ที่ build จากซอร์สบน musl

```sh
apk add libx11 libxcursor libxrandr libxi libxkbcommon xkeyboard-config \
        wayland-libs-client alsa-lib \
        vulkan-loader mesa-vulkan-swrast \
        mesa-gl mesa-egl mesa-dri-gallium \
        xdg-desktop-portal
```

- สำหรับ VM ใช้ `mesa-vulkan-swrast` เป็น Vulkan แบบซอฟต์แวร์ หากมี GPU ให้ใช้ไดรเวอร์ที่ตรงกับอุปกรณ์ โปรแกรมยังใช้ Mesa GL ได้เมื่อไม่มี Vulkan แต่อาจช้าลง
- กล่องเปิดและบันทึกไฟล์ใช้ `xdg-desktop-portal` กับ backend อย่าง `-gtk` หรือ `-kde` บน wlroots ที่ใช้ `-wlr` สามารถติดตั้ง `zenity` สำหรับกล่องเลือกไฟล์ ส่วน `xkeyboard-config` ให้ข้อมูลแป้นพิมพ์ XKB
- Void Linux แบบ musl ใช้ตัวโหลด `/lib/ld-musl-x86_64.so.1` และแพ็กเกจเทียบเท่า เช่น `libX11 libXcursor libXrandr libXi libxkbcommon xkeyboard-config wayland alsa-lib vulkan-loader mesa xdg-desktop-portal`
- การ build บน Alpine ต้องมี `build-base pkgconf alsa-lib-dev` เพิ่มเติม โปรแกรมอ่านฟอนต์จาก `/usr/share/fonts` และมีฟอนต์สำหรับงานนำเสนอที่ฝังมาในแอป

### FreeBSD และเว็บ

| เป้าหมาย | รูปแบบไฟล์ |
|---|---|
| FreeBSD x86_64 | `ppt4me-<ver>-freebsd-x86_64.tar.gz` |
| เว็บ WebAssembly | `ppt4me-web-<ver>.zip` สำหรับนำไปโฮสต์บนเซิร์ฟเวอร์ไฟล์สแตติก |

เปิดเว็บแอปได้จาก GitHub Pages [ppt4Me บนเว็บ](https://veevie55.github.io/ppt4me/) · [คู่มือโฮสต์เว็บ](packaging/web/README.md)

<a name="the-crafting-apps"></a>

## เครื่องมือสร้างสรรค์ของ ArtCraft

DeckCraft เป็นหนึ่งในเครื่องมือสร้างสรรค์โอเพนซอร์สที่ทีม ArtCraft พัฒนาด้วย Rust แต่ละโปรแกรมใช้งานได้แยกกัน [รวมแอป ArtCraft](https://getartcraft.com/apps)

| แอป | ใช้ทำอะไร | โค้ด | เว็บไซต์ |
|---|---|---|---|
| PhotoCraft | แก้ไขรูปภาพด้วยเลเยอร์ มาสก์ ข้อความ และไฟล์ PSD | [GitHub](https://github.com/storytold/photocraft) | [เว็บไซต์](https://getartcraft.com/apps/photocraft) |
| VectorCraft | วาดภาพประกอบเวกเตอร์ | [GitHub](https://github.com/storytold/vectorcraft) | [เว็บไซต์](https://getartcraft.com/apps/vectorcraft) |
| FilmCraft | ตัดต่อวิดีโอ ปรับสี และจัดการเสียง | [GitHub](https://github.com/storytold/filmcraft) | [เว็บไซต์](https://getartcraft.com/apps/filmcraft) |
| LightCraft | จัดคลังรูปภาพและประมวลผลไฟล์ RAW | [GitHub](https://github.com/storytold/lightcraft) | [เว็บไซต์](https://getartcraft.com/apps/lightcraft) |
| PdfCraft | อ่าน จัดระเบียบ และปกป้องไฟล์ PDF | [GitHub](https://github.com/storytold/pdfcraft) | [เว็บไซต์](https://getartcraft.com/apps/pdfcraft) |
| EffectCraft | สร้างโมชั่นกราฟิกและเอฟเฟกต์ภาพ | [GitHub](https://github.com/storytold/effectcraft) | [เว็บไซต์](https://getartcraft.com/apps/effectcraft) |
| DesignCraft | จัดหน้าและเตรียมงานสิ่งพิมพ์ | [GitHub](https://github.com/storytold/designcraft) | [เว็บไซต์](https://getartcraft.com/apps/designcraft) |
| FigCraft | ออกแบบหน้าจอและต้นแบบ | [GitHub](https://github.com/storytold/figcraft) | [เว็บไซต์](https://getartcraft.com/apps/figcraft) |
| WordCraft | จัดทำเอกสารและประมวลผลคำ | [GitHub](https://github.com/storytold/wordcraft) | [เว็บไซต์](https://getartcraft.com/apps/wordcraft) |
| SoundCraft | บันทึกและแก้ไขเสียง | [GitHub](https://github.com/storytold/soundcraft) | [เว็บไซต์](https://getartcraft.com/apps/soundcraft) |
| DeckCraft | สร้างสไลด์และงานนำเสนอ | [GitHub](https://github.com/storytold/deckcraft) | [เว็บไซต์](https://getartcraft.com/apps/deckcraft) |
| CADCraft | ออกแบบโดยใช้คอมพิวเตอร์ช่วย | [GitHub](https://github.com/storytold/cadcraft) | [เว็บไซต์](https://getartcraft.com/apps/cadcraft) |
| GridCraft | ทำงานกับสเปรดชีตและข้อมูล | [GitHub](https://github.com/storytold/gridcraft) | [เว็บไซต์](https://getartcraft.com/apps/gridcraft) |
| TextureCraft | ระบายพื้นผิว 3 มิติ | [GitHub](https://github.com/storytold/texturecraft) | [เว็บไซต์](https://getartcraft.com/apps/texturecraft) |
| Craft Anything | ศึกษาการทำงานของซอฟต์แวร์และสร้างเครื่องมือของตนเอง | [GitHub](https://github.com/storytold/craft-anything) | [เว็บไซต์](https://getartcraft.com/apps/craft-anything) |
| SolidCraft | ออกแบบ CAD 3 มิติแบบพาราเมตริก โดยชุมชน Tangency Labs | [GitHub](https://github.com/tangency-labs/solidcraft) | |

ArtCraft ยังมีสตูดิโอสร้างภาพและวิดีโอด้วย AI สำหรับศิลปิน ชุมชน Discord เปิดให้ผู้ที่ทำงานสร้างสรรค์ทุกแขนงแชร์งาน ถามคำถาม แจ้งปัญหา และเสนอฟีเจอร์ [สตูดิโอ ArtCraft](https://getartcraft.com/) · [Discord](https://discord.gg/artcraft)

<a name="license-and-credits"></a>

## สัญญาอนุญาตและเครดิต

DeckCraft ใช้สัญญาอนุญาตแบบคู่ ผู้ใช้เลือก [MIT](LICENSE-MIT) หรือ [Apache-2.0](LICENSE-APACHE) ได้ ลิขสิทธิ์ © 2026 ทีม ArtCraft และผู้ร่วมพัฒนา DeckCraft รายการประกาศที่ต้องเก็บไว้ระบุใน [NOTICE](NOTICE)

ฟอนต์ ไอคอน รูปภาพ และทรัพยากรที่รวมมากับโปรแกรมมีสัญญาอนุญาตของตนเอง ธีม เค้าโครง รูปร่าง ไอคอน และสไลด์ตัวอย่างของ DeckCraft เป็นงานที่สร้างขึ้นสำหรับโครงการ รวมถึงส่วนที่สร้างจากโค้ด

ชื่อ เครื่องหมายคำ และโลโก้ ArtCraft เป็นเครื่องหมายการค้าของทีม ArtCraft และอยู่นอกขอบเขตสัญญาอนุญาตของโค้ด ใช้ได้ในรูปเดิมในบริบทของ repo และ DeckCraft ต้นทางเท่านั้น โครงการ fork และฉบับดัดแปลงต้องนำเครื่องหมายเหล่านั้นออก

<p align="center">
  <sub>พัฒนาโดยทีมและชุมชน <a href="https://getartcraft.com/">ArtCraft</a></sub>
</p>
