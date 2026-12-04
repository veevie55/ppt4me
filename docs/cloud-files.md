# เปิดและบันทึกงานนำเสนอใน Google Drive และ OneDrive

เลือก **File › Open › Google Drive or OneDrive** เพื่อเรียกดู PowerPoint ใน 100 รายการแรกของโฟลเดอร์รากของบัญชี Google Drive หรือ OneDrive หรือวางลิงก์แชร์เดิม ลิงก์แชร์ยังเปิดได้ทั้ง desktop และเว็บ และยังบันทึกกลับได้เมื่อบัญชีที่ลงชื่อเข้าใช้มีสิทธิ์แก้ไขไฟล์ ใช้ลิงก์แชร์สำหรับไฟล์ในโฟลเดอร์อื่นหรือไฟล์ที่แชร์มาจากบัญชีอื่น

ไฟล์ส่วนตัวต้องลงชื่อเข้าใช้ผ่าน OAuth ใน browser; ppt4Me ใช้ PKCE สำหรับ Microsoft และไม่ขอ client secret; token อยู่ในหน่วยความจำระหว่างคำขอเท่านั้น ตั้ง public OAuth client ID ของ Google และ Microsoft ที่ **Preferences › Cloud access** ก่อนเปิดไฟล์ส่วนตัว บน GitHub Pages ID จะถูกตั้งค่าเริ่มต้นจาก repository variables `PPT4ME_GOOGLE_OAUTH_CLIENT_ID` และ `PPT4ME_MICROSOFT_OAUTH_CLIENT_ID`

## Google Drive

เปิด Google Drive API และสร้าง OAuth client ที่เหมาะกับแพลตฟอร์ม: **Desktop app** สำหรับ native desktop; **Web application** สำหรับเว็บและ GitHub Pages โดยเพิ่ม Authorized JavaScript origin ของเว็บ (เช่น `https://veevie55.github.io`) ใส่ client ID ใน Preferences หรือ repository variable สำหรับ Pages การเรียกดูและเปิดขอสิทธิ์ `drive.readonly`; การบันทึกขอสิทธิ์ `drive` เพื่ออัปเดตไฟล์ Google Slides หรือ PowerPoint ที่เลือก

## OneDrive

ลงทะเบียนแอปใน Microsoft Entra และตั้ง **Supported account types** เป็น **Accounts in any organizational directory and personal Microsoft accounts** (`signInAudience: AzureADandPersonalMicrosoftAccount`, หรือ `userAudience: All`) เพราะ Web App ใช้ `/common/` endpoint ทั้งตอน authorize และแลก token การตั้งเป็น Consumer-only ใช้กับ `/common/` ไม่ได้และทำให้ลงชื่อเข้าใช้ล้มเหลว แอปรองรับทั้งบัญชีงาน/โรงเรียนและบัญชี Microsoft ส่วนตัว รวมถึงลิงก์ SharePoint

เพิ่มแพลตฟอร์มให้ตรงกับการใช้งาน: **Mobile and desktop applications** พร้อมเปิด public client flows สำหรับ native desktop; **Single-page application** สำหรับเว็บและ GitHub Pages โดยลงทะเบียน redirect URI ของ Pages แบบตรงตัว `https://veevie55.github.io/ppt4me/` โค้ดใช้ authorization code flow กับ PKCE และสร้าง redirect URI จาก URL ปัจจุบัน จึงต้องลงทะเบียน URI ให้ตรงกับตำแหน่งที่เปิดเว็บแอป สำหรับ Trunk dev server ให้ลงทะเบียน `http://127.0.0.1:8768/` แยกต่างหาก

แอปต้องมี delegated permissions `Files.Read`, `Files.ReadWrite.All` และ `User.Read`; ตั้ง application (client) ID เดียวกันใน **Preferences › Cloud access** และ GitHub repository variable `PPT4ME_MICROSOFT_OAUTH_CLIENT_ID` สำหรับ Pages ห้ามใส่ client secret ในเว็บ การเรียกดูจะแสดงไฟล์ PowerPoint ใน 100 รายการแรกของโฟลเดอร์ราก OneDrive ที่ลงชื่อเข้าใช้

## การบันทึกกลับ

ไฟล์ Google Slides และไฟล์ PowerPoint รุ่นใหม่ที่รองรับจะบันทึกทับรายการเดิมเมื่อบัญชีมีสิทธิ์แก้ไข OneDrive ตรวจสอบเวอร์ชันก่อนเขียนเพื่อป้องกันการทับการแก้ไขจากที่อื่น ไฟล์ `.ppt` และ `.pps` จะสร้างสำเนา `.pptx` และ `.ppsx` ในโฟลเดอร์เดิม โดยเก็บไฟล์ต้นฉบับไว้
