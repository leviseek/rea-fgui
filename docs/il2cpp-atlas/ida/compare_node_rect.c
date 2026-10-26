/* line: 0, address: 0x1803a6da0 */ __int64 __fastcall sub_1803A6DA0(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   int v3; // ecx
/* line: 3 */   int v4; // eax
/* line: 4 */ 
/* line: 5 */   if ( !a2
/* line: 6 */     || (*(_DWORD *)(a2 + 24) <= *(_DWORD *)(a2 + 28) ? (v3 = *(_DWORD *)(a2 + 28)) : (v3 = *(_DWORD *)(a2 + 24)), !a3) )
/* line: 7 */   {
/* line: 8, address: 0x1803a6dd2 */     sub_18020E270();
/* line: 9 */   }
/* line: 10, address: 0x1803a6dbd */   v4 = *(_DWORD *)(a3 + 28);
/* line: 11, address: 0x1803a6dc5 */   if ( *(_DWORD *)(a3 + 24) > v4 )
/* line: 12, address: 0x1803a6dc7 */     v4 = *(_DWORD *)(a3 + 24);
/* line: 13, address: 0x1803a6dcd */   return (unsigned int)(v4 - v3);
/* line: 14 */ }