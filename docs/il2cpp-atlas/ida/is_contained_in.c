/* line: 0, address: 0x1803a9d00 */ bool __fastcall sub_1803A9D00(__int64 a1, _DWORD *a2, _DWORD *a3)
/* line: 1 */ {
/* line: 2, address: 0x1803a9d0c */   if ( !a2 || !a3 )
/* line: 3, address: 0x1803a9d51 */     sub_18020E270(a1, a2, a3);
/* line: 4, address: 0x1803a9d45 */   return a2[4] >= a3[4] && a2[5] >= a3[5] && a2[4] + a2[6] <= a3[4] + a3[6] && a2[5] + a2[7] <= a3[5] + a3[7];
/* line: 5 */ }