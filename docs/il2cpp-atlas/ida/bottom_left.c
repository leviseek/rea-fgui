/* line: 0, address: 0x1803a9410 */ __int64 __fastcall sub_1803A9410(__int64 a1, _DWORD *a2, __int64 a3, unsigned __int8 a4)
/* line: 1 */ {
/* line: 2 */   int v5; // edi
/* line: 3 */   int v6; // esi
/* line: 4 */   __int64 v7; // r14
/* line: 5 */   __int64 v8; // rbx
/* line: 6 */   __int64 v9; // rax
/* line: 7 */   int v10; // r15d
/* line: 8 */   unsigned int v11; // ebp
/* line: 9 */   _DWORD *v12; // rax
/* line: 10 */   int v13; // ecx
/* line: 11 */ 
/* line: 12, address: 0x1803a942e */   v5 = a3;
/* line: 13, address: 0x1803a9431 */   v6 = (int)a2;
/* line: 14, address: 0x1803a9433 */   v7 = a1;
/* line: 15, address: 0x1803a9436 */   if ( !byte_18297CCCC )
/* line: 16 */   {
/* line: 17, address: 0x1803a943f */     sub_18020DF90(&unk_182810F28);
/* line: 18, address: 0x1803a944b */     sub_18020DF90(&qword_182810FB8);
/* line: 19, address: 0x1803a9450 */     byte_18297CCCC = 1;
/* line: 20 */   }
/* line: 21, address: 0x1803a9457 */   v8 = *(_QWORD *)(v7 + 48);
/* line: 22, address: 0x1803a9468 */   if ( !v8 )
/* line: 23, address: 0x1803a9468 */     goto LABEL_23;
/* line: 24, address: 0x1803a946e */   *(_DWORD *)(v8 + 44) = 0x7FFFFFFF;
/* line: 25, address: 0x1803a9475 */   v9 = *(_QWORD *)(v7 + 40);
/* line: 26, address: 0x1803a947c */   if ( !v9 )
/* line: 27, address: 0x1803a947c */     goto LABEL_23;
/* line: 28, address: 0x1803a9482 */   v10 = *(_DWORD *)(v9 + 24);
/* line: 29, address: 0x1803a9486 */   v11 = 0;
/* line: 30, address: 0x1803a948b */   if ( v10 > 0 )
/* line: 31 */   {
/* line: 32, address: 0x1803a9491 */     while ( 1 )
/* line: 33 */     {
/* line: 34, address: 0x1803a9491 */       a1 = *(_QWORD *)(v7 + 40);
/* line: 35, address: 0x1803a9498 */       if ( !a1 )
/* line: 36, address: 0x1803a9498 */         break;
/* line: 37, address: 0x1803a94a7 */       v12 = (_DWORD *)sub_180CA5080(a1, v11, qword_182810FB8);
/* line: 38, address: 0x1803a94ac */       a2 = v12;
/* line: 39, address: 0x1803a94b2 */       if ( !v12 )
/* line: 40, address: 0x1803a94b2 */         break;
/* line: 41, address: 0x1803a94c0 */       if ( v12[6] >= v6 && v12[7] >= v5 )
/* line: 42 */       {
/* line: 43, address: 0x1803a94c5 */         v13 = v5 + v12[5];
/* line: 44, address: 0x1803a94d4 */         if ( v13 < *(_DWORD *)(v8 + 44) || v13 == *(_DWORD *)(v8 + 44) && v12[4] < *(_DWORD *)(v8 + 48) )
/* line: 45 */         {
/* line: 46, address: 0x1803a94d9 */           *(_DWORD *)(v8 + 16) = v12[4];
/* line: 47, address: 0x1803a94df */           *(_DWORD *)(v8 + 20) = v12[5];
/* line: 48, address: 0x1803a94e2 */           *(_DWORD *)(v8 + 24) = v6;
/* line: 49, address: 0x1803a94e5 */           *(_DWORD *)(v8 + 28) = v5;
/* line: 50, address: 0x1803a94e8 */           *(_DWORD *)(v8 + 44) = v13;
/* line: 51, address: 0x1803a94ee */           *(_DWORD *)(v8 + 48) = v12[4];
/* line: 52, address: 0x1803a94f1 */           *(_BYTE *)(v8 + 32) = 0;
/* line: 53 */         }
/* line: 54 */       }
/* line: 55, address: 0x1803a9503 */       if ( (a4 & *(_BYTE *)(v7 + 24)) != 0 && v12[6] >= v5 && v12[7] >= v6 )
/* line: 56 */       {
/* line: 57, address: 0x1803a9509 */         a3 = (unsigned int)(v6 + v12[5]);
/* line: 58, address: 0x1803a951a */         if ( (int)a3 < *(_DWORD *)(v8 + 44) || (_DWORD)a3 == *(_DWORD *)(v8 + 44) && v12[4] < *(_DWORD *)(v8 + 48) )
/* line: 59 */         {
/* line: 60, address: 0x1803a951f */           *(_DWORD *)(v8 + 16) = v12[4];
/* line: 61, address: 0x1803a9525 */           *(_DWORD *)(v8 + 20) = v12[5];
/* line: 62, address: 0x1803a9528 */           *(_DWORD *)(v8 + 24) = v5;
/* line: 63, address: 0x1803a952b */           *(_DWORD *)(v8 + 28) = v6;
/* line: 64, address: 0x1803a952e */           *(_DWORD *)(v8 + 44) = a3;
/* line: 65, address: 0x1803a9535 */           *(_DWORD *)(v8 + 48) = v12[4];
/* line: 66, address: 0x1803a9538 */           *(_BYTE *)(v8 + 32) = 1;
/* line: 67 */         }
/* line: 68 */       }
/* line: 69, address: 0x1803a9541 */       if ( (int)++v11 >= v10 )
/* line: 70, address: 0x1803a9541 */         return v8;
/* line: 71 */     }
/* line: 72 */ LABEL_23:
/* line: 73, address: 0x1803a9568 */     sub_18020E270(a1, a2, a3);
/* line: 74 */   }
/* line: 75, address: 0x1803a9547 */   return v8;
/* line: 76 */ }