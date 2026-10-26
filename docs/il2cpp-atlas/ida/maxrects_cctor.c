/* line: 0, address: 0x1803aa930 */ __int64 sub_1803AA930()
/* line: 1 */ {
/* line: 2 */   _DWORD *v0; // rax
/* line: 3 */   __int64 v1; // rdx
/* line: 4 */   __int64 v2; // rcx
/* line: 5 */   __int64 v3; // r8
/* line: 6 */   __int64 v4; // r9
/* line: 7 */ 
/* line: 8, address: 0x1803aa93b */   if ( !byte_18297CCD5 )
/* line: 9 */   {
/* line: 10, address: 0x1803aa944 */     sub_18020DF90(&qword_1827DBD38);
/* line: 11, address: 0x1803aa950 */     sub_18020DF90(&qword_1827D3DF8);
/* line: 12, address: 0x1803aa955 */     byte_18297CCD5 = 1;
/* line: 13 */   }
/* line: 14, address: 0x1803aa968 */   v0 = (_DWORD *)sub_18020D460(qword_1827DBD38, 3i64);
/* line: 15, address: 0x1803aa970 */   if ( !v0 )
/* line: 16, address: 0x1803aa9b7 */     sub_18020E270(v2, v1, v3);
/* line: 17, address: 0x1803aa983 */   if ( v0[6] <= 1u || (v0[9] = 1, v0[6] <= 2u) )
/* line: 18, address: 0x1803aa9bd */     sub_18020E260(v2, v1, v3, v4);
/* line: 19, address: 0x1803aa985 */   v0[10] = 2;
/* line: 20, address: 0x1803aa99a */   **(_QWORD **)(qword_1827D3DF8 + 184) = v0;
/* line: 21, address: 0x1803aa9ae */   return sub_18020D3E0(*(_QWORD *)(qword_1827D3DF8 + 184), v0);
/* line: 22 */ }