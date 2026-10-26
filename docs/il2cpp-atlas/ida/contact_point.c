/* line: 0, address: 0x1803a9570 */ __int64 __fastcall sub_1803A9570(__int64 a1, __int64 a2, __int64 a3, unsigned __int8 a4)
/* line: 1 */ {
/* line: 2 */   int v5; // esi
/* line: 3 */   int v6; // ebp
/* line: 4 */   __int64 v7; // r15
/* line: 5 */   __int64 v8; // rbx
/* line: 6 */   __int64 v9; // rax
/* line: 7 */   int v10; // r12d
/* line: 8 */   unsigned int v11; // r14d
/* line: 9 */   _DWORD *v12; // rax
/* line: 10 */   _DWORD *v13; // rdi
/* line: 11 */   int v14; // ecx
/* line: 12 */   int v15; // eax
/* line: 13 */ 
/* line: 14, address: 0x1803a9587 */   v5 = a3;
/* line: 15, address: 0x1803a958a */   v6 = a2;
/* line: 16, address: 0x1803a958c */   v7 = a1;
/* line: 17, address: 0x1803a958f */   if ( !byte_18297CCD2 )
/* line: 18 */   {
/* line: 19, address: 0x1803a9598 */     sub_18020DF90(&unk_182810F28);
/* line: 20, address: 0x1803a95a4 */     sub_18020DF90(&qword_182810FB8);
/* line: 21, address: 0x1803a95a9 */     byte_18297CCD2 = 1;
/* line: 22 */   }
/* line: 23, address: 0x1803a95b0 */   v8 = *(_QWORD *)(v7 + 48);
/* line: 24, address: 0x1803a95c6 */   if ( !v8 )
/* line: 25, address: 0x1803a95c6 */     goto LABEL_19;
/* line: 26, address: 0x1803a95cc */   *(_DWORD *)(v8 + 44) = -1;
/* line: 27, address: 0x1803a95d3 */   *(_DWORD *)(v8 + 48) = 0;
/* line: 28, address: 0x1803a95da */   v9 = *(_QWORD *)(v7 + 40);
/* line: 29, address: 0x1803a95e1 */   if ( !v9 )
/* line: 30, address: 0x1803a95e1 */     goto LABEL_19;
/* line: 31, address: 0x1803a95e7 */   v10 = *(_DWORD *)(v9 + 24);
/* line: 32, address: 0x1803a95eb */   v11 = 0;
/* line: 33, address: 0x1803a95f1 */   if ( v10 > 0 )
/* line: 34 */   {
/* line: 35, address: 0x1803a9600 */     while ( 1 )
/* line: 36 */     {
/* line: 37, address: 0x1803a9600 */       a1 = *(_QWORD *)(v7 + 40);
/* line: 38, address: 0x1803a9607 */       if ( !a1 )
/* line: 39, address: 0x1803a9607 */         break;
/* line: 40, address: 0x1803a9617 */       v12 = (_DWORD *)sub_180CA5080(a1, v11, qword_182810FB8);
/* line: 41, address: 0x1803a961c */       v13 = v12;
/* line: 42, address: 0x1803a9622 */       if ( !v12 )
/* line: 43, address: 0x1803a9622 */         break;
/* line: 44, address: 0x1803a9630 */       if ( v12[6] >= v6 && v12[7] >= v5 )
/* line: 45 */       {
/* line: 46, address: 0x1803a9651 */         v14 = sub_1803A8C30(v7, v12[4], v12[5], v6, v5);
/* line: 47, address: 0x1803a9656 */         if ( v14 > *(_DWORD *)(v8 + 44) )
/* line: 48 */         {
/* line: 49, address: 0x1803a965b */           *(_DWORD *)(v8 + 16) = v13[4];
/* line: 50, address: 0x1803a9661 */           *(_DWORD *)(v8 + 20) = v13[5];
/* line: 51, address: 0x1803a9664 */           *(_DWORD *)(v8 + 24) = v6;
/* line: 52, address: 0x1803a9667 */           *(_DWORD *)(v8 + 28) = v5;
/* line: 53, address: 0x1803a966a */           *(_DWORD *)(v8 + 44) = v14;
/* line: 54, address: 0x1803a966d */           *(_BYTE *)(v8 + 32) = 0;
/* line: 55 */         }
/* line: 56 */       }
/* line: 57, address: 0x1803a967f */       if ( (a4 & *(_BYTE *)(v7 + 24)) != 0 && v13[6] >= v5 && v13[7] >= v6 )
/* line: 58 */       {
/* line: 59, address: 0x1803a969b */         v15 = sub_1803A8C30(v7, v13[4], v13[5], v5, v6);
/* line: 60, address: 0x1803a96a3 */         if ( v15 > *(_DWORD *)(v8 + 44) )
/* line: 61 */         {
/* line: 62, address: 0x1803a96a8 */           *(_DWORD *)(v8 + 16) = v13[4];
/* line: 63, address: 0x1803a96ae */           *(_DWORD *)(v8 + 20) = v13[5];
/* line: 64, address: 0x1803a96b1 */           *(_DWORD *)(v8 + 24) = v5;
/* line: 65, address: 0x1803a96b4 */           *(_DWORD *)(v8 + 28) = v6;
/* line: 66, address: 0x1803a96b7 */           *(_DWORD *)(v8 + 44) = v15;
/* line: 67, address: 0x1803a96ba */           *(_BYTE *)(v8 + 32) = 1;
/* line: 68 */         }
/* line: 69 */       }
/* line: 70, address: 0x1803a96c4 */       if ( (int)++v11 >= v10 )
/* line: 71, address: 0x1803a96c4 */         return v8;
/* line: 72 */     }
/* line: 73 */ LABEL_19:
/* line: 74, address: 0x1803a96e8 */     sub_18020E270(a1, a2, a3);
/* line: 75 */   }
/* line: 76, address: 0x1803a96ca */   return v8;
/* line: 77 */ }