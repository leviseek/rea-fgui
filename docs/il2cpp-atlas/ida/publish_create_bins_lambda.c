/* line: 0, address: 0x18036fb20 */ __int64 __fastcall sub_18036FB20(_QWORD *a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v4; // rax
/* line: 3 */   __int64 v5; // rbx
/* line: 4 */   __int64 v6; // rbx
/* line: 5 */   __int64 v7; // rsi
/* line: 6 */   __int64 v8; // rax
/* line: 7 */ 
/* line: 8, address: 0x18036fb30 */   if ( !byte_18297C804 )
/* line: 9 */   {
/* line: 10, address: 0x18036fb39 */     sub_18020DF90(&qword_1827D3E98);
/* line: 11, address: 0x18036fb3e */     byte_18297C804 = 1;
/* line: 12 */   }
/* line: 13, address: 0x18036fb45 */   v4 = a1[5];
/* line: 14, address: 0x18036fb85 */   if ( !v4
/* line: 15 */     || (v5 = *(_QWORD *)(v4 + 88)) == 0
/* line: 16 */     || (v6 = *(_QWORD *)(v5 + 32), v7 = sub_18020E210(qword_1827D3E98), sub_1803A8A50(v7, v6), !v7) )
/* line: 17 */   {
/* line: 18, address: 0x18036fbb5 */     sub_18020E270(a1, a2, a3);
/* line: 19 */   }
/* line: 20, address: 0x18036fb91 */   v8 = sub_1803A8020(v7, a1[3], 0i64);
/* line: 21, address: 0x18036fb9a */   a1[2] = v8;
/* line: 22, address: 0x18036fba1 */   return sub_18020D3E0(a1 + 2, v8);
/* line: 23 */ }