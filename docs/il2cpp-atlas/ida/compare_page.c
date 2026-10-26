/* line: 0, address: 0x1803a6de0 */ __int64 __fastcall sub_1803A6DE0(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v5; // rax
/* line: 3 */ 
/* line: 4, address: 0x1803a6df7 */   if ( !byte_18297CCDB )
/* line: 5 */   {
/* line: 6, address: 0x1803a6e00 */     sub_18020DF90(&unk_182810F28);
/* line: 7, address: 0x1803a6e05 */     byte_18297CCDB = 1;
/* line: 8 */   }
/* line: 9, address: 0x1803a6e26 */   if ( !a3 || (v5 = *(_QWORD *)(a3 + 16)) == 0 || !a2 || (a1 = *(_QWORD *)(a2 + 16)) == 0 )
/* line: 10, address: 0x1803a6e39 */     sub_18020E270(a1, a2, a3);
/* line: 11, address: 0x1803a6e2e */   return (unsigned int)(*(_DWORD *)(v5 + 24) - *(_DWORD *)(a1 + 24));
/* line: 12 */ }