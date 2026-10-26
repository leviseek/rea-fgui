/* line: 0, address: 0x1803a71b0 */ __int64 __fastcall sub_1803A71B0(__int64 a1, __int64 a2, __int64 a3, __int64 a4, __int64 a5)
/* line: 1 */ {
/* line: 2 */   __int64 v5; // r13
/* line: 3 */   __int64 v6; // rax
/* line: 4 */   __int64 v7; // rbx
/* line: 5 */   __int64 v8; // rsi
/* line: 6 */   unsigned int v9; // r15d
/* line: 7 */   int v10; // ebp
/* line: 8 */   unsigned int v11; // r12d
/* line: 9 */   __int64 v12; // rax
/* line: 10 */   __int64 v13; // rbx
/* line: 11 */   char v14; // di
/* line: 12 */   __int64 v15; // rdi
/* line: 13 */   __int64 v16; // rax
/* line: 14 */   __int64 v17; // rdi
/* line: 15 */   int v18; // ebx
/* line: 16 */   __int64 v19; // rsi
/* line: 17 */   __int64 v20; // rax
/* line: 18 */   __int64 v21; // rdx
/* line: 19 */   __int64 v22; // rax
/* line: 20 */   __int64 v23; // rax
/* line: 21 */   __int64 v24; // rbx
/* line: 22 */   __int64 v25; // rax
/* line: 23 */   __int64 v26; // rax
/* line: 24 */   int v28; // [rsp+20h] [rbp-58h]
/* line: 25 */   __int64 v29; // [rsp+28h] [rbp-50h]
/* line: 26 */   __int64 v30; // [rsp+30h] [rbp-48h]
/* line: 27 */   char v31; // [rsp+88h] [rbp+10h]
/* line: 28 */   int v32; // [rsp+90h] [rbp+18h]
/* line: 29 */   int v33; // [rsp+98h] [rbp+20h]
/* line: 30 */ 
/* line: 31, address: 0x1803a71b0 */   v33 = a4;
/* line: 32, address: 0x1803a71b5 */   v32 = a3;
/* line: 33, address: 0x1803a71ba */   v31 = a2;
/* line: 34, address: 0x1803a71cd */   v5 = a1;
/* line: 35, address: 0x1803a71d0 */   if ( !byte_18297CCD9 )
/* line: 36 */   {
/* line: 37, address: 0x1803a71d9 */     sub_18020DF90(&qword_182810BB8);
/* line: 38, address: 0x1803a71e5 */     sub_18020DF90(&qword_182810B20);
/* line: 39, address: 0x1803a71f1 */     sub_18020DF90(&unk_182810F28);
/* line: 40, address: 0x1803a71fd */     sub_18020DF90(&qword_182810FB8);
/* line: 41, address: 0x1803a7209 */     sub_18020DF90(&qword_182825220);
/* line: 42, address: 0x1803a7215 */     sub_18020DF90(&qword_1827D3DF8);
/* line: 43, address: 0x1803a721a */     byte_18297CCD9 = 1;
/* line: 44 */   }
/* line: 45, address: 0x1803a7221 */   v6 = qword_1827D3DF8;
/* line: 46, address: 0x1803a7228 */   v7 = 0i64;
/* line: 47, address: 0x1803a722a */   v29 = 0i64;
/* line: 48, address: 0x1803a722f */   if ( !*(_DWORD *)(qword_1827D3DF8 + 224) )
/* line: 49 */   {
/* line: 50, address: 0x1803a723a */     il2cpp_runtime_class_init(qword_1827D3DF8);
/* line: 51, address: 0x1803a723f */     v6 = qword_1827D3DF8;
/* line: 52 */   }
/* line: 53, address: 0x1803a725f */   v8 = **(_QWORD **)(v6 + 184);
/* line: 54, address: 0x1803a726c */   v30 = v8;
/* line: 55, address: 0x1803a7285 */   if ( !v8 || !a5 )
/* line: 56, address: 0x1803a7285 */     goto LABEL_55;
/* line: 57, address: 0x1803a728e */   v9 = 0;
/* line: 58, address: 0x1803a7291 */   v10 = *(_DWORD *)(a5 + 24);
/* line: 59, address: 0x1803a7295 */   v28 = *(_DWORD *)(v8 + 24);
/* line: 60, address: 0x1803a729b */   if ( v28 > 0 )
/* line: 61 */   {
/* line: 62, address: 0x1803a72a1 */     while ( 1 )
/* line: 63 */     {
/* line: 64, address: 0x1803a72a5 */       if ( v9 >= *(_DWORD *)(v8 + 24) )
/* line: 65 */ LABEL_56:
/* line: 66, address: 0x1803a75cb */         sub_18020E260(a1, a2, a3, a4);
/* line: 67, address: 0x1803a72ae */       v11 = *(_DWORD *)(v8 + 4i64 * (int)v9 + 32);
/* line: 68, address: 0x1803a72b3 */       v12 = *(_QWORD *)(v5 + 24);
/* line: 69, address: 0x1803a72ba */       if ( !v12 )
/* line: 70, address: 0x1803a72ba */         goto LABEL_55;
/* line: 71, address: 0x1803a72c0 */       v13 = *(_QWORD *)(v5 + 16);
/* line: 72, address: 0x1803a72c4 */       v14 = *(_BYTE *)(v12 + 24);
/* line: 73, address: 0x1803a72cb */       if ( !v13 )
/* line: 74, address: 0x1803a72cb */         goto LABEL_55;
/* line: 75, address: 0x1803a72d8 */       if ( !byte_18297CCC5 )
/* line: 76 */       {
/* line: 77, address: 0x1803a72e1 */         sub_18020DF90(&qword_182810BB8);
/* line: 78, address: 0x1803a72ed */         sub_18020DF90(&unk_182810C48);
/* line: 79, address: 0x1803a72f9 */         sub_18020DF90(&qword_1827DEC48);
/* line: 80, address: 0x1803a72fe */         byte_18297CCC5 = 1;
/* line: 81 */       }
/* line: 82, address: 0x1803a730c */       *(_DWORD *)(v13 + 16) = v32;
/* line: 83, address: 0x1803a7316 */       *(_DWORD *)(v13 + 20) = v33;
/* line: 84, address: 0x1803a7319 */       *(_BYTE *)(v13 + 24) = v14;
/* line: 85, address: 0x1803a732e */       v15 = sub_18020E210(qword_1827DEC48);
/* line: 86, address: 0x1803a7331 */       nullsub_4(v15, 0i64);
/* line: 87, address: 0x1803a733d */       a2 = 0i64;
/* line: 88, address: 0x1803a733f */       *(_DWORD *)(v15 + 40) = -1;
/* line: 89, address: 0x1803a7346 */       *(_DWORD *)(v15 + 24) = v32;
/* line: 90, address: 0x1803a7350 */       *(_DWORD *)(v15 + 28) = v33;
/* line: 91, address: 0x1803a7353 */       *(_QWORD *)(v15 + 16) = 0i64;
/* line: 92, address: 0x1803a7357 */       a1 = *(_QWORD *)(v13 + 32);
/* line: 93, address: 0x1803a735e */       if ( !a1 )
/* line: 94, address: 0x1803a735e */         goto LABEL_55;
/* line: 95, address: 0x1803a7364 */       a3 = *(unsigned int *)(a1 + 24);
/* line: 96, address: 0x1803a7368 */       ++*(_DWORD *)(a1 + 28);
/* line: 97, address: 0x1803a736b */       *(_DWORD *)(a1 + 24) = 0;
/* line: 98, address: 0x1803a7371 */       if ( (int)a3 > 0 )
/* line: 99 */       {
/* line: 100, address: 0x1803a737a */         sub_181280870(*(_QWORD *)(a1 + 16), 0i64, a3, 0i64);
/* line: 101, address: 0x1803a737f */         a2 = 0i64;
/* line: 102 */       }
/* line: 103, address: 0x1803a7381 */       a1 = *(_QWORD *)(v13 + 40);
/* line: 104, address: 0x1803a7388 */       if ( !a1 )
/* line: 105, address: 0x1803a7388 */         goto LABEL_55;
/* line: 106, address: 0x1803a738e */       a3 = *(unsigned int *)(a1 + 24);
/* line: 107, address: 0x1803a7392 */       ++*(_DWORD *)(a1 + 28);
/* line: 108, address: 0x1803a7395 */       *(_DWORD *)(a1 + 24) = 0;
/* line: 109, address: 0x1803a739b */       if ( (int)a3 > 0 )
/* line: 110, address: 0x1803a73a6 */         sub_181280870(*(_QWORD *)(a1 + 16), 0i64, a3, 0i64);
/* line: 111, address: 0x1803a73ab */       a1 = *(_QWORD *)(v13 + 40);
/* line: 112, address: 0x1803a73b2 */       if ( !a1 )
/* line: 113, address: 0x1803a73b2 */         goto LABEL_55;
/* line: 114, address: 0x1803a73b8 */       a4 = qword_182810BB8;
/* line: 115, address: 0x1803a73bf */       ++*(_DWORD *)(a1 + 28);
/* line: 116, address: 0x1803a73c2 */       a2 = *(_QWORD *)(a1 + 16);
/* line: 117, address: 0x1803a73c6 */       a3 = *(int *)(a1 + 24);
/* line: 118, address: 0x1803a73cd */       if ( !a2 )
/* line: 119, address: 0x1803a73cd */         goto LABEL_55;
/* line: 120, address: 0x1803a73d7 */       if ( (unsigned int)a3 < *(_DWORD *)(a2 + 24) )
/* line: 121 */       {
/* line: 122, address: 0x1803a73f6 */         *(_DWORD *)(a1 + 24) = a3 + 1;
/* line: 123, address: 0x1803a73fd */         if ( (unsigned int)a3 >= *(_DWORD *)(a2 + 24) )
/* line: 124, address: 0x1803a73fd */           goto LABEL_56;
/* line: 125, address: 0x1803a7403 */         *(_QWORD *)(a2 + 8 * a3 + 32) = v15;
/* line: 126, address: 0x1803a7413 */         sub_18020D3E0(a2 + 32 + 8 * a3, v15);
/* line: 127 */       }
/* line: 128 */       else
/* line: 129 */       {
/* line: 130, address: 0x1803a73eb */         sub_180CED120(a1, v15, *(_QWORD *)(*(_QWORD *)(*(_QWORD *)(a4 + 32) + 192i64) + 112i64));
/* line: 131 */       }
/* line: 132, address: 0x1803a7418 */       v16 = *(_QWORD *)(v5 + 24);
/* line: 133, address: 0x1803a741f */       if ( !v16 )
/* line: 134, address: 0x1803a741f */         goto LABEL_55;
/* line: 135, address: 0x1803a7425 */       if ( *(_BYTE *)(v16 + 45) )
/* line: 136 */       {
/* line: 137, address: 0x1803a7445 */         v17 = sub_18020E210(qword_182825220);
/* line: 138, address: 0x1803a7448 */         sub_180B7C7A0(v17, qword_182810B20);
/* line: 139, address: 0x1803a744d */         v18 = 0;
/* line: 140, address: 0x1803a7451 */         if ( v10 > 0 )
/* line: 141 */         {
/* line: 142, address: 0x1803a7469 */           while ( 1 )
/* line: 143 */           {
/* line: 144, address: 0x1803a7469 */             v19 = *(_QWORD *)(v5 + 16);
/* line: 145, address: 0x1803a7470 */             v20 = sub_180CA5080(a5, (unsigned int)v18, qword_182810FB8);
/* line: 146, address: 0x1803a7478 */             if ( !v19 )
/* line: 147, address: 0x1803a7478 */               goto LABEL_55;
/* line: 148, address: 0x1803a7496 */             if ( !sub_1803A9C00(v19, v20, v11, 0i64) && v18 < v10 )
/* line: 149, address: 0x1803a7496 */               break;
/* line: 150 */ LABEL_33:
/* line: 151, address: 0x1803a74d6 */             if ( ++v18 >= v10 )
/* line: 152 */             {
/* line: 153, address: 0x1803a74d8 */               v8 = v30;
/* line: 154, address: 0x1803a74d8 */               goto LABEL_35;
/* line: 155 */             }
/* line: 156 */           }
/* line: 157, address: 0x1803a74a7 */           while ( 1 )
/* line: 158 */           {
/* line: 159, address: 0x1803a74a7 */             v21 = (unsigned int)v18++;
/* line: 160, address: 0x1803a74ae */             v22 = sub_180CA5080(a5, v21, qword_182810FB8);
/* line: 161, address: 0x1803a74b6 */             if ( !v17 )
/* line: 162, address: 0x1803a74b6 */               break;
/* line: 163, address: 0x1803a74c9 */             sub_180002F30(v17, v22, qword_182810BB8);
/* line: 164, address: 0x1803a74d0 */             if ( v18 >= v10 )
/* line: 165, address: 0x1803a74d0 */               goto LABEL_33;
/* line: 166 */           }
/* line: 167 */ LABEL_55:
/* line: 168, address: 0x1803a75c5 */           sub_18020E270(a1, a2, a3);
/* line: 169 */         }
/* line: 170 */ LABEL_35:
/* line: 171, address: 0x1803a74dd */         a1 = *(_QWORD *)(v5 + 16);
/* line: 172, address: 0x1803a74e4 */         if ( !a1 )
/* line: 173, address: 0x1803a74e4 */           goto LABEL_55;
/* line: 174, address: 0x1803a74ec */         v23 = sub_1803A97E0(a1, 0i64, a3);
/* line: 175, address: 0x1803a74f1 */         v24 = v23;
/* line: 176, address: 0x1803a74f7 */         if ( !v23 )
/* line: 177, address: 0x1803a74f7 */           goto LABEL_55;
/* line: 178, address: 0x1803a7501 */         *(_QWORD *)(v23 + 24) = v17;
/* line: 179, address: 0x1803a7508 */         sub_18020D3E0(v23 + 24, v17);
/* line: 180 */       }
/* line: 181 */       else
/* line: 182 */       {
/* line: 183, address: 0x1803a7513 */         if ( v9 >= *(_DWORD *)(v8 + 24) )
/* line: 184, address: 0x1803a7513 */           goto LABEL_56;
/* line: 185, address: 0x1803a7519 */         a1 = *(_QWORD *)(v5 + 16);
/* line: 186, address: 0x1803a7523 */         if ( !a1 )
/* line: 187, address: 0x1803a7523 */           goto LABEL_55;
/* line: 188, address: 0x1803a7539 */         v24 = sub_1803A9E50(a1, a5, *(unsigned int *)(v8 + 4i64 * (int)v9 + 32));
/* line: 189 */       }
/* line: 190, address: 0x1803a7544 */       if ( !v31 )
/* line: 191, address: 0x1803a7544 */         goto LABEL_59;
/* line: 192, address: 0x1803a7549 */       if ( !v24 )
/* line: 193, address: 0x1803a7549 */         goto LABEL_55;
/* line: 194, address: 0x1803a754b */       v25 = *(_QWORD *)(v24 + 24);
/* line: 195, address: 0x1803a7552 */       if ( !v25 )
/* line: 196, address: 0x1803a7552 */         goto LABEL_55;
/* line: 197, address: 0x1803a7558 */       if ( *(int *)(v25 + 24) <= 0 )
/* line: 198 */       {
/* line: 199 */ LABEL_59:
/* line: 200, address: 0x1803a755d */         if ( !v24 )
/* line: 201, address: 0x1803a755d */           goto LABEL_55;
/* line: 202, address: 0x1803a755f */         v26 = *(_QWORD *)(v24 + 16);
/* line: 203, address: 0x1803a7566 */         if ( !v26 )
/* line: 204, address: 0x1803a7566 */           goto LABEL_55;
/* line: 205, address: 0x1803a7568 */         if ( *(_DWORD *)(v26 + 24) )
/* line: 206 */         {
/* line: 207, address: 0x1803a7581 */           if ( v29 && *(float *)(v29 + 32) > *(float *)(v24 + 32) )
/* line: 208, address: 0x1803a7581 */             v24 = v29;
/* line: 209, address: 0x1803a7585 */           v29 = v24;
/* line: 210 */         }
/* line: 211 */       }
/* line: 212, address: 0x1803a7592 */       if ( (int)++v9 >= v28 )
/* line: 213, address: 0x1803a7598 */         return v29;
/* line: 214 */     }
/* line: 215 */   }
/* line: 216, address: 0x1803a759d */   return v7;
/* line: 217 */ }