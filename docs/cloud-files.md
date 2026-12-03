# เปิดและบันทึกงานนำเสนอใน Google Drive และ OneDrive

เลือก **File › Open › Google Drive or OneDrive** เพื่อวางลิงก์แชร์ บนเดสก์ท็อปยังเรียกดูงานนำเสนอที่รองรับใน 100 รายการแรกของโฟลเดอร์ราก ใช้ลิงก์แชร์สำหรับไฟล์ในโฟลเดอร์อื่นหรือไฟล์ที่แชร์มาจากบัญชีอื่น เว็บรองรับการเปิดผ่านลิงก์แชร์

ไฟล์ส่วนตัวต้องลงชื่อเข้าใช้ผ่าน OAuth ใน browser ของระบบ ppt4Me ใช้ PKCE และไม่ขอ client secret; token อยู่ในหน่วยความจำระหว่างคำขอเท่านั้น ตั้ง public OAuth client ID ของ Google และ Microsoft ที่ **Preferences › Cloud access** ก่อนเปิดไฟล์ส่วนตัว

## Google Drive

เปิด Google Drive API และสร้าง OAuth client ประเภท **Desktop app** ใน Google Cloud Console ใส่ client ID ใน Preferences การเรียกดูและเปิดขอสิทธิ์ `drive.readonly`; การบันทึกขอสิทธิ์ `drive` เพื่ออัปเดตไฟล์ Google Slides หรือ PowerPoint ที่เลือก

## OneDrive

ลงทะเบียนแอปใน Microsoft Entra และเพิ่มแพลตฟอร์ม **Mobile and desktop applications** พร้อมเปิด public client flows แอปต้องมี delegated permissions `Files.Read` และ `Files.ReadWrite.All`; ใส่ application (client) ID ใน Preferences การเรียกดูจะแสดงไฟล์ใน OneDrive ของบัญชีที่ลงชื่อเข้าใช้

## การบันทึกกลับ

ไฟล์ Google Slides และไฟล์ PowerPoint รุ่นใหม่ที่รองรับจะบันทึกทับรายการเดิมเมื่อบัญชีมีสิทธิ์แก้ไข OneDrive ตรวจสอบเวอร์ชันก่อนเขียนเพื่อป้องกันการทับการแก้ไขจากที่อื่น ไฟล์ `.ppt` และ `.pps` จะสร้างสำเนา `.pptx` และ `.ppsx` ในโฟลเดอร์เดิม โดยเก็บไฟล์ต้นฉบับไว้
