/* line: 0, address: 0x1803ac2c0 */ void __fastcall sub_1803AC2C0(__int64 a1)
/* line: 1 */ {
/* line: 2 */   __int64 v2; // rbx
/* line: 3 */ 
/* line: 4, address: 0x1803ac2d4 */   if ( !byte_18297CCE0 )
/* line: 5 */   {
/* line: 6, address: 0x1803ac2dd */     sub_18020DF90(&qword_182810B20);
/* line: 7, address: 0x1803ac2e9 */     sub_18020DF90(&qword_182825220);
/* line: 8, address: 0x1803ac2ee */     byte_18297CCE0 = 1;
/* line: 9 */   }
/* line: 10, address: 0x1803ac2fa */   nullsub_4(a1, 0i64);
/* line: 11, address: 0x1803ac315 */   v2 = sub_18020E210(qword_182825220);
/* line: 12, address: 0x1803ac318 */   sub_180B7C7A0(v2, qword_182810B20);
/* line: 13, address: 0x1803ac321 */   *(_QWORD *)(a1 + 16) = v2;
/* line: 14, address: 0x18020d3e0 */   JUMPOUT(0x18020D3E0i64);
/* line: 15 */ }