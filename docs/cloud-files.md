# เปิดและบันทึกงานนำเสนอใน Google Drive และ OneDrive

เลือก **File › Open › Google Drive or OneDrive** เพื่อเรียกดู PowerPoint ใน 100 รายการแรกของโฟลเดอร์รากของบัญชี Google Drive หรือ OneDrive หรือวางลิงก์แชร์เดิม ลิงก์แชร์ยังเปิดได้ทั้ง desktop และเว็บ และยังบันทึกกลับได้เมื่อบัญชีที่ลงชื่อเข้าใช้มีสิทธิ์แก้ไขไฟล์ ใช้ลิงก์แชร์สำหรับไฟล์ในโฟลเดอร์อื่นหรือไฟล์ที่แชร์มาจากบัญชีอื่น

ไฟล์ส่วนตัวต้องลงชื่อเข้าใช้ผ่าน OAuth ใน browser; ppt4Me ใช้ PKCE สำหรับ Microsoft และไม่ขอ client secret; token อยู่ในหน่วยความจำระหว่างคำขอเท่านั้น ตั้ง public OAuth client ID ของ Google และ Microsoft ที่ **Preferences › Cloud access** ก่อนเปิดไฟล์ส่วนตัว บน GitHub Pages ID จะถูกตั้งค่าเริ่มต้นจาก repository variables `PPT4ME_GOOGLE_OAUTH_CLIENT_ID` และ `PPT4ME_MICROSOFT_OAUTH_CLIENT_ID`

## Google Drive

เปิด Google Drive API และสร้าง OAuth client ที่เหมาะกับแพลตฟอร์ม: **Desktop app** สำหรับ native desktop; **Web application** สำหรับเว็บและ GitHub Pages โดยเพิ่ม Authorized JavaScript origin ของเว็บ (เช่น `https://veevie55.github.io`) ใส่ client ID ใน Preferences หรือ repository variable สำหรับ Pages การเรียกดูและเปิดขอสิทธิ์ `drive.readonly`; การบันทึกขอสิทธิ์ `drive` เพื่ออัปเดตไฟล์ Google Slides หรือ PowerPoint ที่เลือก

## OneDrive

ลงทะเบียนแอปใน Microsoft Entra และเพิ่มแพลตฟอร์มให้ตรงกับการใช้งาน: **Mobile and desktop applications** พร้อมเปิด public client flows สำหรับ native desktop; **Single-page application** สำหรับเว็บและ GitHub Pages โดยลงทะเบียน redirect URI ของ Pages แบบตรงตัว (เช่น `https://veevie55.github.io/ppt4me/`) แอปต้องมี delegated permissions `Files.Read`, `Files.ReadWrite.All` และ `User.Read`; ใส่ application (client) ID ใน Preferences หรือ repository variable สำหรับ Pages การเรียกดูจะแสดงไฟล์ PowerPoint ใน 100 รายการแรกของโฟลเดอร์ราก OneDrive ที่ลงชื่อเข้าใช้

## การบันทึกกลับ

ไฟล์ Google Slides และไฟล์ PowerPoint รุ่นใหม่ที่รองรับจะบันทึกทับรายการเดิมเมื่อบัญชีมีสิทธิ์แก้ไข OneDrive ตรวจสอบเวอร์ชันก่อนเขียนเพื่อป้องกันการทับการแก้ไขจากที่อื่น ไฟล์ `.ppt` และ `.pps` จะสร้างสำเนา `.pptx` และ `.ppsx` ในโฟลเดอร์เดิม โดยเก็บไฟล์ต้นฉบับไว้
