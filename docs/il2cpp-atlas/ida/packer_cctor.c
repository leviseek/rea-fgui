/* line: 0, address: 0x1803a89c0 */ __int64 sub_1803A89C0()
/* line: 1 */ {
/* line: 2 */   __int64 v0; // rbx
/* line: 3 */ 
/* line: 4, address: 0x1803a89cd */   if ( !byte_18297CCDC )
/* line: 5 */   {
/* line: 6, address: 0x1803a89d6 */     sub_18020DF90(&qword_1827D52D8);
/* line: 7, address: 0x1803a89e2 */     sub_18020DF90(&qword_1827C5518);
/* line: 8, address: 0x1803a89ee */     sub_18020DF90(&qword_1827D3E98);
/* line: 9, address: 0x1803a89f3 */     byte_18297CCDC = 1;
/* line: 10 */   }
/* line: 11, address: 0x1803a8a10 */   v0 = sub_18020E210(qword_1827C5518);
/* line: 12, address: 0x1803a8a13 */   sub_180B7C7A0(v0, qword_1827D52D8);
/* line: 13, address: 0x1803a8a26 */   **(_QWORD **)(qword_1827D3E98 + 184) = v0;
/* line: 14, address: 0x1803a8a3a */   return sub_18020D3E0(*(_QWORD *)(qword_1827D3E98 + 184), v0);
/* line: 15 */ }