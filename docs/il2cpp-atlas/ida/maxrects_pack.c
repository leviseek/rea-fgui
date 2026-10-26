/* line: 0, address: 0x1803a9e50 */ __int64 __fastcall sub_1803A9E50(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   unsigned int v3; // r12d
/* line: 3 */   __int64 v4; // rbx
/* line: 4 */   __int64 v6; // rax
/* line: 5 */   __int64 v7; // r14
/* line: 6 */   int i; // esi
/* line: 7 */   unsigned int v9; // ebp
/* line: 8 */   __int64 v10; // rbx
/* line: 9 */   int v11; // edi
/* line: 10 */   __int64 v12; // rax
/* line: 11 */   __int64 v13; // rax
/* line: 12 */   int v14; // ecx
/* line: 13 */   __int64 v15; // rax
/* line: 14 */   __int64 v16; // rbx
/* line: 15 */ 
/* line: 16, address: 0x1803a9e61 */   v3 = a3;
/* line: 17, address: 0x1803a9e64 */   v4 = a2;
/* line: 18, address: 0x1803a9e6a */   if ( !byte_18297CCC7 )
/* line: 19 */   {
/* line: 20, address: 0x1803a9e73 */     sub_18020DF90(&qword_182810D70);
/* line: 21, address: 0x1803a9e7f */     sub_18020DF90(&qword_182810E08);
/* line: 22, address: 0x1803a9e8b */     sub_18020DF90(&unk_182810F28);
/* line: 23, address: 0x1803a9e97 */     sub_18020DF90(&qword_182810FB8);
/* line: 24, address: 0x1803a9ea3 */     sub_18020DF90(&qword_1827DEC48);
/* line: 25, address: 0x1803a9ea8 */     byte_18297CCC7 = 1;
/* line: 26 */   }
/* line: 27, address: 0x1803a9ec6 */   if ( !v4 )
/* line: 28, address: 0x1803a9ec6 */     goto LABEL_17;
/* line: 29, address: 0x1803a9edc */   v6 = sub_180C7E080(v4, 0i64, *(unsigned int *)(v4 + 24), qword_182810D70);
/* line: 30, address: 0x1803a9ee1 */   v7 = v6;
/* line: 31, address: 0x1803a9ee7 */   if ( !v6 )
/* line: 32, address: 0x1803a9ee7 */     goto LABEL_17;
/* line: 33, address: 0x1803a9ef2 */   for ( i = *(_DWORD *)(v6 + 24); i > 0; --i )
/* line: 34 */   {
/* line: 35, address: 0x1803a9f07 */     v9 = -1;
/* line: 36, address: 0x1803a9f16 */     v10 = sub_18020E210(qword_1827DEC48);
/* line: 37, address: 0x1803a9f19 */     nullsub_4(v10, 0i64);
/* line: 38, address: 0x1803a9f1e */     *(_DWORD *)(v10 + 40) = -1;
/* line: 39, address: 0x1803a9f21 */     v11 = 0;
/* line: 40, address: 0x1803a9f23 */     *(_DWORD *)(v10 + 44) = 0x7FFFFFFF;
/* line: 41, address: 0x1803a9f2a */     *(_DWORD *)(v10 + 48) = 0x7FFFFFFF;
/* line: 42, address: 0x1803a9fcb */     do
/* line: 43 */     {
/* line: 44, address: 0x1803a9f4c */       v12 = sub_180CA5080(v7, (unsigned int)v11, qword_182810FB8);
/* line: 45, address: 0x1803a9f5d */       v13 = sub_1803AA3A0(a1, v12, v3, 0i64);
/* line: 46, address: 0x1803a9f62 */       a2 = v13;
/* line: 47, address: 0x1803a9f68 */       if ( !v13 )
/* line: 48, address: 0x1803a9f68 */         goto LABEL_17;
/* line: 49, address: 0x1803a9f6e */       v14 = *(_DWORD *)(v10 + 44);
/* line: 50, address: 0x1803a9f7e */       if ( *(_DWORD *)(v13 + 44) < v14 || *(_DWORD *)(v13 + 44) == v14 && *(_DWORD *)(v13 + 48) < *(_DWORD *)(v10 + 48) )
/* line: 51 */       {
/* line: 52, address: 0x1803a9f83 */         v9 = v11;
/* line: 53, address: 0x1803a9f85 */         *(_DWORD *)(v10 + 36) = *(_DWORD *)(v13 + 36);
/* line: 54, address: 0x1803a9f8b */         *(_DWORD *)(v10 + 40) = *(_DWORD *)(v13 + 40);
/* line: 55, address: 0x1803a9f91 */         *(_DWORD *)(v10 + 16) = *(_DWORD *)(v13 + 16);
/* line: 56, address: 0x1803a9f97 */         *(_DWORD *)(v10 + 20) = *(_DWORD *)(v13 + 20);
/* line: 57, address: 0x1803a9f9d */         *(_DWORD *)(v10 + 24) = *(_DWORD *)(v13 + 24);
/* line: 58, address: 0x1803a9fa3 */         *(_DWORD *)(v10 + 28) = *(_DWORD *)(v13 + 28);
/* line: 59, address: 0x1803a9faa */         *(_BYTE *)(v10 + 32) = *(_BYTE *)(v13 + 32);
/* line: 60, address: 0x1803a9fb0 */         *(_DWORD *)(v10 + 44) = *(_DWORD *)(v13 + 44);
/* line: 61, address: 0x1803a9fb6 */         *(_DWORD *)(v10 + 48) = *(_DWORD *)(v13 + 48);
/* line: 62, address: 0x1803a9fbd */         *(_BYTE *)(v10 + 52) = *(_BYTE *)(v13 + 52);
/* line: 63, address: 0x1803a9fc4 */         *(_BYTE *)(v10 + 53) = *(_BYTE *)(v13 + 53);
/* line: 64 */       }
/* line: 65, address: 0x1803a9fc7 */       ++v11;
/* line: 66 */     }
/* line: 67, address: 0x1803a9fcb */     while ( v11 < i );
/* line: 68, address: 0x1803a9fd4 */     if ( v9 == -1 )
/* line: 69, address: 0x1803a9fd4 */       break;
/* line: 70, address: 0x1803a9fdf */     sub_1803AA050(a1, (_DWORD *)v10, 0i64);
/* line: 71, address: 0x1803a9ff0 */     sub_180C9BE30(v7, v9, qword_182810E08);
/* line: 72 */   }
/* line: 73, address: 0x1803aa004 */   v15 = sub_1803A97E0(a1, 0i64, a3);
/* line: 74, address: 0x1803aa009 */   v16 = v15;
/* line: 75, address: 0x1803aa00f */   if ( !v15 )
/* line: 76 */ LABEL_17:
/* line: 77, address: 0x1803aa042 */     sub_18020E270(a1, a2, a3);
/* line: 78, address: 0x1803aa015 */   *(_QWORD *)(v15 + 24) = v7;
/* line: 79, address: 0x1803aa01c */   sub_18020D3E0(v15 + 24, v7);
/* line: 80, address: 0x1803aa021 */   return v16;
/* line: 81 */ }