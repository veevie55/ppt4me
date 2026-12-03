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
  รุ่นที่เผยแพร่ของ fork นี้รองรับเฉพาะเว็บเบราว์เซอร์เท่าน้้น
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

สรุป **12 หมวด** จากโค้ด `0b86f26b` ([ซอร์สอ้างอิง](https://github.com/veevie55/ppt4me/commit/0b86f26b731e8b8103a14aa39d56780c5dd7e6a6)) ณ 2 ธันวาคม 2026 · ระยะ Alpha; รายการนี้เป็นภาพรวม ไม่ใช่การรับรองความเข้ากันได้ทุกกรณี

![ppt4Me — ภาพรวม 12 หมวดความสามารถ](assets/readme/ppt4me-features.svg)

<details>
<summary><b>ดูรายละเอียดความสามารถทั้ง 12 หมวด</b></summary>

| หมวด | ความสามารถ |
|---|---|
| **โครงสร้างสไลด์** | แม่แบบ เค้าโครงพร้อม placeholder และการสืบทอดสไตล์ ชุดสี/ฟอนต์ Slide Master, Notes/Handout Master หมวดสไลด์ บันทึกย่อ หัว/ท้ายกระดาษ และขนาดกำหนดเอง |
| **ออกแบบและจัดวาง** | เปลี่ยนธีม พื้นหลัง Design Ideas ออฟไลน์ จัดแนว กระจาย กลุ่ม จัดลำดับชั้น เลือกวัตถุ และเส้นช่วยจัดวาง |
| **วาดและปรับรูปร่าง** | รูปร่างสำเร็จ เส้นเชื่อม วาดอิสระ แก้จุด รวม/ตัด/แยก ลวดลาย ไล่สี เส้นประ เงา แสงเรือง ขอบนุ่ม ภาพสะท้อน และแก้ค่ารูปร่าง 3-D ที่รองรับ |
| **ข้อความและภาษาไทย** | ข้อความและฟิลด์ ลิงก์ รายการหัวข้อย่อย/เลข คอลัมน์ จัดย่อหน้า ปรับขนาดอัตโนมัติ ข้อความแนวตั้ง ค้นหาและแทนที่ UI ภาษาไทย ฟอนต์สำรองและการจัดกระจายแบบไทย |
| **รูปภาพและสื่อ** | แทรกภาพ ครอบตัด ปรับสี สไตล์/เอฟเฟกต์ บีบอัดภาพ แทรก/เล่นเสียงและวิดีโอที่รองรับ (ขึ้นกับตัวเล่นและแพลตฟอร์ม); ตั้งค่าการเล่นและตัดช่วง |
| **ตาราง กราฟ SmartArt** | สร้าง/แก้ไขตารางและสไตล์ แผนภูมิและ SmartArt เบื้องต้น แทรกองค์ประกอบข้อมูลตามที่โมเดลรองรับ |
| **นำเสนอและภาพเคลื่อนไหว** | แสดงสไลด์เต็มจอ Presenter View ปากกา ซ้อมจับเวลา เล่นสื่อ การเปลี่ยนสไลด์รวม Morph และ animation เข้า เน้น ออก เคลื่อนตามเส้นทางหรือทีละย่อหน้า |
| **ตรวจทานและกู้คืน** | ความคิดเห็น ตอบกลับ resolve ตรวจคำสะกดตามพจนานุกรม ตรวจ accessibility ประวัติ Undo/Redo กู้คืนเอกสารที่ยังไม่บันทึก เปิดสำเนาซ่อมเมื่อพบข้อมูลเสียหายโดยไม่ทับต้นฉบับ |
| **ไฟล์งานนำเสนอ** | เปิด/บันทึก .deckcraft และ OOXML .pptx/.pptm/.ppsx/.ppsm/.potx/.potm; นำเข้า PowerPoint 97–2003 .ppt/.pot/.pps เป็นไฟล์ใหม่; รองรับโครงร่างข้อความ/RTF ตามตัวอ่านและเขียน; ไม่รองรับเปิดไฟล์นำเสนอที่เข้ารหัสรหัสผ่าน และไม่กล่าวอ้างการรัน VBA |
| **ส่งออกและพิมพ์** | ส่งออก PDF มี text layer แบบสไลด์ บันทึกย่อ หรือเอกสารประกอบ; เลือกช่วง/กระดาษ; PNG JPEG GIF เคลื่อนไหว โครงร่างข้อความ และ RTF ตามชนิดที่รองรับ |
| **งานนำเสนอบนคลาวด์** | บนเดสก์ท็อปเรียกดูรายการไฟล์ 100 รายการแรกในโฟลเดอร์รากของ Google Drive หรือ OneDrive และเปิดผ่านลิงก์แชร์ได้; เว็บเปิดผ่านลิงก์แชร์; Google Slides และ PowerPoint ที่รองรับบันทึกกลับได้เมื่อบัญชีมีสิทธิ์; PPT/PPS สร้าง PPTX/PPSX ใหม่และเก็บต้นฉบับไว้; ตั้ง OAuth ใน Preferences |
| **ระบบอัตโนมัติและเว็บ** | คำสั่งรหัสเดียวผ่านเอนจิน CLI, JSON control, MCP stdio และการเชื่อมแอปด้วย token; จำกัด read/write roots; เว็บ WebAssembly ใช้ WebGPU หรือ WebGL2; รุ่นที่เผยแพร่ของ fork นี้ Linux และเว็บ |

</details>

[ทะเบียนคำสั่งในซอร์ส](crates/engine/src/cmd.rs) · [ระบบอัตโนมัติ](#agents-cli-and-mcp)

การบันทึกกลับใช้ OAuth client ID ที่ตั้งค่าใน Preferences และต้องให้ Google Drive หรือ Microsoft Graph `Files.ReadWrite.All` ตามผู้ให้บริการ Google Slides และไฟล์ PowerPoint ที่รองรับจะบันทึกทับไฟล์เดิมเมื่อบัญชีที่ยืนยันตัวตนมีสิทธิ์แก้ไข; ไฟล์ `.ppt` และ `.pps` จะสร้างไฟล์ `.pptx` และ `.ppsx` ใหม่ในโฟลเดอร์เดียวกัน บนเดสก์ท็อปจะแสดงรายการไฟล์ 100 รายการแรกในโฟลเดอร์ราก; ใช้ลิงก์แชร์เพื่อเปิดไฟล์จากโฟลเดอร์อื่น เฉพาะ build ที่เผยแพร่ผ่าน GitHub Pages เท่านั้นที่อ่านค่าเริ่มต้นจาก repository variables `PPT4ME_GOOGLE_OAUTH_CLIENT_ID` และ `PPT4ME_MICROSOFT_OAUTH_CLIENT_ID`; build แบบอื่นจะไม่ฝัง client ID เหล่านี้ ดู [วิธีตั้งค่าและข้อจำกัดของไฟล์คลาวด์](docs/cloud-files.md)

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

การ build เว็บให้ใช้ `bash tools/build_web_app.sh` ซึ่งจะดึงและตรวจสอบฐานข้อมูลฟอนต์โอเพนซอร์สที่ตรึง revision ไว้ใน `assets/fonts/system-db/` ก่อนคอมไพล์ วิธีนี้ใช้ทั้งกับ build ในเครื่องและ GitHub Pages [รายละเอียดฐานข้อมูลฟอนต์](assets/fonts/SYSTEM-DATABASE.md) [craft-fonts](https://github.com/storytold/craft-fonts)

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

DeckCraft ต้นทางยังอยู่ในระยะ **อัลฟา** ตัวเลขจากเอกสารต้นทาง (84% ของฟีเจอร์ที่ติดตาม, 92% ของฟีเจอร์หลักที่วัดผลแล้ว และความพร้อมใช้งานประมาณ 55%) เป็นข้อมูลอ้างอิงจาก upstream ไม่ใช่ผลทดสอบใหม่ของ fork นี้

<a name="downloads"></a>

## ดาวน์โหลด

เลือกไฟล์จาก release ที่ต้องการ เพราะแต่ละรุ่นสร้างแพ็กเกจตามเป้าหมายที่เลือกใน workflow ตารางต่อไปนี้แสดงรูปแบบชื่อไฟล์ที่โปรเจกต์ใช้ โดย `<ver>` คือเลขรุ่น ตรวจสอบ SHA‑256 ของไฟล์ที่ดาวน์โหลดด้วย `SHA256SUMS.txt` ใน release [รุ่นล่าสุด](https://github.com/veevie55/ppt4me/releases/latest) · [ทุกรุ่น](https://github.com/veevie55/ppt4me/releases)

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

### เว็บ

เปิดเว็บแอปได้จาก GitHub Pages [ppt4Me บนเว็บ](https://veevie55.github.io/ppt4me/).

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
