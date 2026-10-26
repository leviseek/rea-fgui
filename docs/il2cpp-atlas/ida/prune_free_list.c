/* line: 0, address: 0x1803aa1b0 */ void __fastcall sub_1803AA1B0(__int64 a1, unsigned int *a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v3; // rsi
/* line: 3 */   __int64 v4; // rbp
/* line: 4 */   int v5; // ebp
/* line: 5 */   unsigned int v6; // r14d
/* line: 6 */   unsigned int v7; // edi
/* line: 7 */   __int64 v8; // rax
/* line: 8 */   _DWORD *v9; // rbx
/* line: 9 */   unsigned int *v10; // rax
/* line: 10 */   __int64 v11; // r9
/* line: 11 */   __int64 v12; // rax
/* line: 12 */   _DWORD *v13; // rbx
/* line: 13 */   _DWORD *v14; // rax
/* line: 14 */ 
/* line: 15, address: 0x1803aa1c1 */   v3 = a1;
/* line: 16, address: 0x1803aa1c4 */   if ( !byte_18297CCD4 )
/* line: 17 */   {
/* line: 18, address: 0x1803aa1cd */     sub_18020DF90(&qword_182810E08);
/* line: 19, address: 0x1803aa1d9 */     sub_18020DF90(&unk_182810F28);
/* line: 20, address: 0x1803aa1e5 */     sub_18020DF90(&qword_182810FB8);
/* line: 21, address: 0x1803aa1ea */     byte_18297CCD4 = 1;
/* line: 22 */   }
/* line: 23, address: 0x1803aa1f1 */   v4 = *(_QWORD *)(v3 + 40);
/* line: 24, address: 0x1803aa207 */   if ( !v4 )
/* line: 25 */ LABEL_31:
/* line: 26, address: 0x1803aa391 */     sub_18020E270(a1, a2, a3);
/* line: 27, address: 0x1803aa20d */   v5 = *(_DWORD *)(v4 + 24);
/* line: 28, address: 0x1803aa210 */   v6 = 0;
/* line: 29, address: 0x1803aa215 */   if ( v5 <= 0 )
/* line: 30, address: 0x1803aa215 */     return;
/* line: 31, address: 0x1803aa2d6 */   do
/* line: 32 */   {
/* line: 33, address: 0x1803aa224 */     v7 = v6 + 1;
/* line: 34, address: 0x1803aa22a */     if ( (int)(v6 + 1) >= v5 )
/* line: 35, address: 0x1803aa22a */       goto LABEL_16;
/* line: 36, address: 0x1803aa230 */     while ( 1 )
/* line: 37 */     {
/* line: 38, address: 0x1803aa230 */       a1 = *(_QWORD *)(v3 + 40);
/* line: 39, address: 0x1803aa237 */       if ( !a1 )
/* line: 40, address: 0x1803aa237 */         goto LABEL_31;
/* line: 41, address: 0x1803aa247 */       v8 = sub_180CA5080(a1, v6, qword_182810FB8);
/* line: 42, address: 0x1803aa24c */       a1 = *(_QWORD *)(v3 + 40);
/* line: 43, address: 0x1803aa250 */       v9 = (_DWORD *)v8;
/* line: 44, address: 0x1803aa256 */       if ( !a1 )
/* line: 45, address: 0x1803aa256 */         goto LABEL_31;
/* line: 46, address: 0x1803aa265 */       v10 = (unsigned int *)sub_180CA5080(a1, v7, qword_182810FB8);
/* line: 47, address: 0x1803aa26a */       a2 = v10;
/* line: 48, address: 0x1803aa279 */       if ( !v9 || !v10 )
/* line: 49, address: 0x1803aa279 */         goto LABEL_31;
/* line: 50, address: 0x1803aa27f */       a1 = v10[4];
/* line: 51, address: 0x1803aa285 */       if ( v9[4] >= (int)a1 )
/* line: 52 */       {
/* line: 53, address: 0x1803aa287 */         a1 = v10[5];
/* line: 54, address: 0x1803aa28d */         if ( v9[5] >= (int)a1 )
/* line: 55 */         {
/* line: 56, address: 0x1803aa292 */           a1 = v10[4] + v10[6];
/* line: 57, address: 0x1803aa29d */           if ( v9[4] + v9[6] <= (int)a1 )
/* line: 58, address: 0x1803aa29d */             break;
/* line: 59 */         }
/* line: 60 */       }
/* line: 61, address: 0x1803aa2f6 */       v11 = *(_QWORD *)(v3 + 40);
/* line: 62 */ LABEL_19:
/* line: 63, address: 0x1803aa2fd */       if ( !v11 )
/* line: 64, address: 0x1803aa2fd */         goto LABEL_31;
/* line: 65, address: 0x1803aa30f */       v12 = sub_180CA5080(v11, v7, qword_182810FB8);
/* line: 66, address: 0x1803aa314 */       a1 = *(_QWORD *)(v3 + 40);
/* line: 67, address: 0x1803aa318 */       v13 = (_DWORD *)v12;
/* line: 68, address: 0x1803aa31e */       if ( !a1 )
/* line: 69, address: 0x1803aa31e */         goto LABEL_31;
/* line: 70, address: 0x1803aa32a */       v14 = (_DWORD *)sub_180CA5080(a1, v6, qword_182810FB8);
/* line: 71, address: 0x1803aa337 */       if ( !v13 || !v14 )
/* line: 72, address: 0x1803aa337 */         goto LABEL_31;
/* line: 73, address: 0x1803aa347 */       if ( v13[4] >= v14[4] && v13[5] >= v14[5] )
/* line: 74 */       {
/* line: 75, address: 0x1803aa34f */         a2 = (unsigned int *)(unsigned int)(v14[4] + v14[6]);
/* line: 76, address: 0x1803aa367 */         if ( v13[4] + v13[6] <= (int)a2 && v13[5] + v13[7] <= v14[5] + v14[7] )
/* line: 77 */         {
/* line: 78, address: 0x1803aa369 */           a1 = *(_QWORD *)(v3 + 40);
/* line: 79, address: 0x1803aa370 */           if ( !a1 )
/* line: 80, address: 0x1803aa370 */             goto LABEL_31;
/* line: 81, address: 0x1803aa37b */           sub_180C9BE30(a1, v7, qword_182810E08);
/* line: 82, address: 0x1803aa380 */           --v5;
/* line: 83 */         }
/* line: 84 */       }
/* line: 85, address: 0x1803aa386 */       if ( (int)++v7 >= v5 )
/* line: 86, address: 0x1803aa386 */         goto LABEL_16;
/* line: 87 */     }
/* line: 88, address: 0x1803aa2a5 */     a1 = v10[5] + v10[7];
/* line: 89, address: 0x1803aa2ab */     v11 = *(_QWORD *)(v3 + 40);
/* line: 90, address: 0x1803aa2b1 */     if ( v9[5] + v9[7] > (int)a1 )
/* line: 91, address: 0x1803aa2b1 */       goto LABEL_19;
/* line: 92, address: 0x1803aa2b6 */     if ( !v11 )
/* line: 93, address: 0x1803aa2b6 */       goto LABEL_31;
/* line: 94, address: 0x1803aa2c9 */     sub_180C9BE30(*(_QWORD *)(v3 + 40), v6, qword_182810E08);
/* line: 95, address: 0x1803aa2ce */     --v5;
/* line: 96 */ LABEL_16:
/* line: 97, address: 0x1803aa2d0 */     ++v6;
/* line: 98 */   }
/* line: 99, address: 0x1803aa2d6 */   while ( (int)v6 < v5 );
/* line: 100 */ }