/* line: 0, address: 0x1803aa730 */ char __fastcall sub_1803AA730(__int64 a1, _DWORD *a2, _DWORD *a3)
/* line: 1 */ {
/* line: 2 */   __int64 v5; // rsi
/* line: 3 */   __int64 v6; // rax
/* line: 4 */   __int64 v7; // rax
/* line: 5 */   __int64 v8; // rax
/* line: 6 */   __int64 v9; // rax
/* line: 7 */ 
/* line: 8, address: 0x1803aa74c */   v5 = a1;
/* line: 9, address: 0x1803aa74f */   if ( !byte_18297CCD3 )
/* line: 10 */   {
/* line: 11, address: 0x1803aa758 */     sub_18020DF90(&qword_182810BB8);
/* line: 12, address: 0x1803aa75d */     byte_18297CCD3 = 1;
/* line: 13 */   }
/* line: 14, address: 0x1803aa770 */   if ( !a3 || !a2 )
/* line: 15, address: 0x1803aa770 */     goto LABEL_30;
/* line: 16, address: 0x1803aa7ac */   if ( a3[4] < a2[4] + a2[6] && a3[4] + a3[6] > a2[4] && a3[5] < a2[5] + a2[7] && a3[5] + a3[7] > a2[5] )
/* line: 17 */   {
/* line: 18, address: 0x1803aa7b8 */     if ( a3[5] > a2[5] )
/* line: 19 */     {
/* line: 20, address: 0x1803aa7bf */       v6 = sub_1803ABF00(a2, 0i64);
/* line: 21, address: 0x1803aa7c7 */       if ( !v6 )
/* line: 22, address: 0x1803aa7c7 */         goto LABEL_30;
/* line: 23, address: 0x1803aa7d3 */       *(_DWORD *)(v6 + 28) = a3[5] - *(_DWORD *)(v6 + 20);
/* line: 24, address: 0x1803aa7d6 */       a1 = *(_QWORD *)(v5 + 40);
/* line: 25, address: 0x1803aa7dd */       if ( !a1 )
/* line: 26, address: 0x1803aa7dd */         goto LABEL_30;
/* line: 27, address: 0x1803aa7ed */       sub_180002F30(a1, v6, qword_182810BB8);
/* line: 28 */     }
/* line: 29, address: 0x1803aa800 */     if ( a3[5] + a3[7] < a2[5] + a2[7] )
/* line: 30 */     {
/* line: 31, address: 0x1803aa807 */       v7 = sub_1803ABF00(a2, 0i64);
/* line: 32, address: 0x1803aa80f */       if ( !v7 )
/* line: 33, address: 0x1803aa80f */         goto LABEL_30;
/* line: 34, address: 0x1803aa81b */       *(_DWORD *)(v7 + 20) = a3[5] + a3[7];
/* line: 35, address: 0x1803aa82a */       *(_DWORD *)(v7 + 28) = a2[5] + a2[7] - a3[7] - a3[5];
/* line: 36, address: 0x1803aa82d */       a1 = *(_QWORD *)(v5 + 40);
/* line: 37, address: 0x1803aa834 */       if ( !a1 )
/* line: 38, address: 0x1803aa834 */         goto LABEL_30;
/* line: 39, address: 0x1803aa844 */       sub_180002F30(a1, v7, qword_182810BB8);
/* line: 40 */     }
/* line: 41, address: 0x1803aa861 */     if ( a3[5] >= a2[5] + a2[7] || a3[5] + a3[7] <= a2[5] )
/* line: 42, address: 0x1803aa861 */       return 1;
/* line: 43, address: 0x1803aa878 */     if ( a3[4] > a2[4] && a3[4] < a2[4] + a2[6] )
/* line: 44 */     {
/* line: 45, address: 0x1803aa87f */       v8 = sub_1803ABF00(a2, 0i64);
/* line: 46, address: 0x1803aa887 */       if ( !v8 )
/* line: 47, address: 0x1803aa887 */         goto LABEL_30;
/* line: 48, address: 0x1803aa893 */       *(_DWORD *)(v8 + 24) = a3[4] - *(_DWORD *)(v8 + 16);
/* line: 49, address: 0x1803aa896 */       a1 = *(_QWORD *)(v5 + 40);
/* line: 50, address: 0x1803aa89d */       if ( !a1 )
/* line: 51, address: 0x1803aa89d */         goto LABEL_30;
/* line: 52, address: 0x1803aa8ad */       sub_180002F30(a1, v8, qword_182810BB8);
/* line: 53 */     }
/* line: 54, address: 0x1803aa8c0 */     if ( a3[4] + a3[6] >= a2[4] + a2[6] )
/* line: 55, address: 0x1803aa912 */       return 1;
/* line: 56, address: 0x1803aa8c7 */     v9 = sub_1803ABF00(a2, 0i64);
/* line: 57, address: 0x1803aa8cf */     if ( v9 )
/* line: 58 */     {
/* line: 59, address: 0x1803aa8d7 */       *(_DWORD *)(v9 + 16) = a3[4] + a3[6];
/* line: 60, address: 0x1803aa8e6 */       *(_DWORD *)(v9 + 24) = a2[4] + a2[6] - a3[6] - a3[4];
/* line: 61, address: 0x1803aa8e9 */       a1 = *(_QWORD *)(v5 + 40);
/* line: 62, address: 0x1803aa8f0 */       if ( a1 )
/* line: 63 */       {
/* line: 64, address: 0x1803aa8fc */         sub_180002F30(a1, v9, qword_182810BB8);
/* line: 65, address: 0x1803aa8fc */         return 1;
/* line: 66 */       }
/* line: 67 */     }
/* line: 68 */ LABEL_30:
/* line: 69, address: 0x1803aa925 */     sub_18020E270(a1, a2, a3);
/* line: 70 */   }
/* line: 71, address: 0x1803aa903 */   return 0;
/* line: 72 */ }