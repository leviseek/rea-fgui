/* line: 0, address: 0x1803aa050 */ __int64 __fastcall sub_1803AA050(__int64 a1, _DWORD *a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   _DWORD *v3; // rbp
/* line: 3 */   __int64 v4; // rdi
/* line: 4 */   __int64 v5; // rsi
/* line: 5 */   int v6; // esi
/* line: 6 */   unsigned int v7; // ebx
/* line: 7 */   _DWORD *v8; // rax
/* line: 8 */   __int64 v9; // r9
/* line: 9 */ 
/* line: 10, address: 0x1803aa066 */   v3 = a2;
/* line: 11, address: 0x1803aa069 */   v4 = a1;
/* line: 12, address: 0x1803aa06c */   if ( !byte_18297CCCA )
/* line: 13 */   {
/* line: 14, address: 0x1803aa075 */     sub_18020DF90(&qword_182810BB8);
/* line: 15, address: 0x1803aa081 */     sub_18020DF90(&qword_182810E08);
/* line: 16, address: 0x1803aa08d */     sub_18020DF90(&unk_182810F28);
/* line: 17, address: 0x1803aa099 */     sub_18020DF90(&qword_182810FB8);
/* line: 18, address: 0x1803aa09e */     byte_18297CCCA = 1;
/* line: 19 */   }
/* line: 20, address: 0x1803aa0a5 */   v5 = *(_QWORD *)(v4 + 40);
/* line: 21, address: 0x1803aa0b1 */   if ( !v5 )
/* line: 22, address: 0x1803aa0b1 */     goto LABEL_16;
/* line: 23, address: 0x1803aa0b7 */   v6 = *(_DWORD *)(v5 + 24);
/* line: 24, address: 0x1803aa0ba */   v7 = 0;
/* line: 25, address: 0x1803aa0be */   if ( v6 > 0 )
/* line: 26 */   {
/* line: 27, address: 0x1803aa0c0 */     while ( 1 )
/* line: 28 */     {
/* line: 29, address: 0x1803aa0c0 */       a1 = *(_QWORD *)(v4 + 40);
/* line: 30, address: 0x1803aa0c7 */       if ( !a1 )
/* line: 31, address: 0x1803aa0c7 */         break;
/* line: 32, address: 0x1803aa0d6 */       v8 = (_DWORD *)sub_180CA5080(a1, v7, qword_182810FB8);
/* line: 33, address: 0x1803aa0e7 */       if ( sub_1803AA730(v4, v8, v3) )
/* line: 34 */       {
/* line: 35, address: 0x1803aa0f0 */         a1 = *(_QWORD *)(v4 + 40);
/* line: 36, address: 0x1803aa0f7 */         if ( !a1 )
/* line: 37, address: 0x1803aa0f7 */           break;
/* line: 38, address: 0x1803aa106 */         sub_180C9BE30(a1, v7--, qword_182810E08);
/* line: 39, address: 0x1803aa10d */         --v6;
/* line: 40 */       }
/* line: 41, address: 0x1803aa113 */       if ( (int)++v7 >= v6 )
/* line: 42, address: 0x1803aa113 */         goto LABEL_10;
/* line: 43 */     }
/* line: 44 */ LABEL_16:
/* line: 45, address: 0x1803aa195 */     sub_18020E270(a1, a2, a3);
/* line: 46 */   }
/* line: 47 */ LABEL_10:
/* line: 48, address: 0x1803aa115 */   sub_1803AA1B0(v4, 0i64, a3);
/* line: 49, address: 0x1803aa11f */   a1 = *(_QWORD *)(v4 + 32);
/* line: 50, address: 0x1803aa126 */   if ( !a1 )
/* line: 51, address: 0x1803aa126 */     goto LABEL_16;
/* line: 52, address: 0x1803aa128 */   v9 = qword_182810BB8;
/* line: 53, address: 0x1803aa12f */   ++*(_DWORD *)(a1 + 28);
/* line: 54, address: 0x1803aa132 */   a2 = *(_DWORD **)(a1 + 16);
/* line: 55, address: 0x1803aa136 */   a3 = *(int *)(a1 + 24);
/* line: 56, address: 0x1803aa13d */   if ( !a2 )
/* line: 57, address: 0x1803aa13d */     goto LABEL_16;
/* line: 58, address: 0x1803aa143 */   if ( (unsigned int)a3 >= a2[6] )
/* line: 59, address: 0x1803aa157 */     return sub_180CED120(a1, v3, *(_QWORD *)(*(_QWORD *)(*(_QWORD *)(v9 + 32) + 192i64) + 112i64));
/* line: 60, address: 0x1803aa175 */   *(_DWORD *)(a1 + 24) = a3 + 1;
/* line: 61, address: 0x1803aa17c */   if ( (unsigned int)a3 >= a2[6] )
/* line: 62, address: 0x1803aa19b */     sub_18020E260(a1, a2, a3, v9);
/* line: 63, address: 0x1803aa17e */   *(_QWORD *)&a2[2 * a3 + 8] = v3;
/* line: 64, address: 0x1803aa15c */   return sub_18020D3E0(&a2[2 * a3 + 8], v3);
/* line: 65 */ }