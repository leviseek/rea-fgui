/* line: 0, address: 0x1803a97e0 */ __int64 __fastcall sub_1803A97E0(__int64 a1, __int64 a2, __int64 a3)
/* line: 1 */ {
/* line: 2 */   __int64 v3; // rsi
/* line: 3 */   __int64 v4; // rax
/* line: 4 */   unsigned int v5; // edi
/* line: 5 */   unsigned int v6; // r13d
/* line: 6 */   unsigned int v7; // r15d
/* line: 7 */   int v8; // r12d
/* line: 8 */   int v9; // ebp
/* line: 9 */   __int64 v10; // rax
/* line: 10 */   __int64 v11; // rbx
/* line: 11 */   int v12; // r14d
/* line: 12 */   int v13; // r15d
/* line: 13 */   __int64 v14; // rbp
/* line: 14 */   __int64 v15; // rbx
/* line: 15 */   __int64 v16; // rax
/* line: 16 */   __int64 v17; // r14
/* line: 17 */   float v18; // xmm6_4
/* line: 18 */   int v19; // r14d
/* line: 19 */   __int64 v20; // rax
/* line: 20 */   int v21; // ebx
/* line: 21 */   __int64 v22; // rax
/* line: 22 */   unsigned int v23; // eax
/* line: 23 */   __m128i v24; // xmm0
/* line: 24 */   __int64 result; // rax
/* line: 25 */   unsigned int v26; // [rsp+B8h] [rbp+60h]
/* line: 26 */ 
/* line: 27, address: 0x1803a97f2 */   v3 = a1;
/* line: 28, address: 0x1803a97f5 */   if ( !byte_18297CCC8 )
/* line: 29 */   {
/* line: 30, address: 0x1803a97fe */     sub_18020DF90(&qword_182810D70);
/* line: 31, address: 0x1803a980a */     sub_18020DF90(&unk_182810F28);
/* line: 32, address: 0x1803a9816 */     sub_18020DF90(&qword_182810FB8);
/* line: 33, address: 0x1803a9822 */     sub_18020DF90(&qword_1827D3858);
/* line: 34, address: 0x1803a982e */     sub_18020DF90(&qword_1827E2AC8);
/* line: 35, address: 0x1803a9833 */     byte_18297CCC8 = 1;
/* line: 36 */   }
/* line: 37, address: 0x1803a983a */   v4 = *(_QWORD *)(v3 + 32);
/* line: 38, address: 0x1803a983e */   v5 = 0;
/* line: 39, address: 0x1803a9845 */   v6 = 0;
/* line: 40, address: 0x1803a984d */   v7 = 0;
/* line: 41, address: 0x1803a985f */   v26 = 0;
/* line: 42, address: 0x1803a9866 */   if ( !v4 )
/* line: 43, address: 0x1803a9866 */     goto LABEL_23;
/* line: 44, address: 0x1803a986c */   v8 = *(_DWORD *)(v4 + 24);
/* line: 45, address: 0x1803a9870 */   v9 = 0;
/* line: 46, address: 0x1803a9875 */   if ( v8 > 0 )
/* line: 47 */   {
/* line: 48, address: 0x1803a9880 */     while ( 1 )
/* line: 49 */     {
/* line: 50, address: 0x1803a9880 */       a1 = *(_QWORD *)(v3 + 32);
/* line: 51, address: 0x1803a9887 */       if ( !a1 )
/* line: 52, address: 0x1803a9887 */         break;
/* line: 53, address: 0x1803a9896 */       v10 = sub_180CA5080(a1, (unsigned int)v9, qword_182810FB8);
/* line: 54, address: 0x1803a989b */       v11 = v10;
/* line: 55, address: 0x1803a98a1 */       if ( !v10 )
/* line: 56, address: 0x1803a98a1 */         break;
/* line: 57, address: 0x1803a98ae */       v12 = *(_DWORD *)(v10 + 16);
/* line: 58, address: 0x1803a98b2 */       v13 = *(_DWORD *)(v10 + 24);
/* line: 59, address: 0x1803a98b6 */       if ( !*(_DWORD *)(qword_1827D3858 + 224) )
/* line: 60, address: 0x1803a98be */         il2cpp_runtime_class_init();
/* line: 61, address: 0x1803a98db */       v6 = sub_18126DBD0(v6, (unsigned int)(v13 + v12), 0i64);
/* line: 62, address: 0x1803a98e7 */       ++v9;
/* line: 63, address: 0x1803a98e9 */       v26 = sub_18126DBD0(v26, (unsigned int)(*(_DWORD *)(v11 + 20) + *(_DWORD *)(v11 + 28)), 0i64);
/* line: 64, address: 0x1803a98ed */       v7 = v26;
/* line: 65, address: 0x1803a98f3 */       if ( v9 >= v8 )
/* line: 66, address: 0x1803a98f3 */         goto LABEL_10;
/* line: 67 */     }
/* line: 68 */ LABEL_23:
/* line: 69, address: 0x1803a9a7b */     sub_18020E270(a1, a2, a3);
/* line: 70 */   }
/* line: 71 */ LABEL_10:
/* line: 72, address: 0x1803a98f5 */   v14 = sub_18020E210(qword_1827E2AC8);
/* line: 73, address: 0x1803a990b */   if ( !byte_18297CCE0 )
/* line: 74 */   {
/* line: 75, address: 0x1803a9914 */     sub_18020DF90(&qword_182810B20);
/* line: 76, address: 0x1803a9920 */     sub_18020DF90(&qword_182825220);
/* line: 77, address: 0x1803a9925 */     byte_18297CCE0 = 1;
/* line: 78 */   }
/* line: 79, address: 0x1803a9931 */   nullsub_4(v14, 0i64);
/* line: 80, address: 0x1803a994c */   v15 = sub_18020E210(qword_182825220);
/* line: 81, address: 0x1803a994f */   sub_180B7C7A0(v15, qword_182810B20);
/* line: 82, address: 0x1803a9958 */   *(_QWORD *)(v14 + 16) = v15;
/* line: 83, address: 0x1803a995f */   sub_18020D3E0(v14 + 16, v15);
/* line: 84, address: 0x1803a9964 */   a3 = *(_QWORD *)(v3 + 32);
/* line: 85, address: 0x1803a996b */   if ( !a3 )
/* line: 86, address: 0x1803a996b */     goto LABEL_23;
/* line: 87, address: 0x1803a9982 */   v16 = sub_180C7E080(*(_QWORD *)(v3 + 32), 0i64, *(unsigned int *)(a3 + 24), qword_182810D70);
/* line: 88, address: 0x1803a998b */   *(_QWORD *)(v14 + 16) = v16;
/* line: 89, address: 0x1803a9992 */   sub_18020D3E0(v14 + 16, v16);
/* line: 90, address: 0x1803a999e */   if ( !byte_18297CCC9 )
/* line: 91 */   {
/* line: 92, address: 0x1803a99a7 */     sub_18020DF90(&unk_182810F28);
/* line: 93, address: 0x1803a99b3 */     sub_18020DF90(&qword_182810FB8);
/* line: 94, address: 0x1803a99b8 */     byte_18297CCC9 = 1;
/* line: 95 */   }
/* line: 96, address: 0x1803a99bf */   v17 = *(_QWORD *)(v3 + 32);
/* line: 97, address: 0x1803a99c3 */   v18 = 0.0;
/* line: 98, address: 0x1803a99c9 */   if ( !v17 )
/* line: 99, address: 0x1803a99c9 */     goto LABEL_23;
/* line: 100, address: 0x1803a99cf */   v19 = *(_DWORD *)(v17 + 24);
/* line: 101, address: 0x1803a99d6 */   if ( v19 > 0 )
/* line: 102 */   {
/* line: 103, address: 0x1803a99e0 */     do
/* line: 104 */     {
/* line: 105, address: 0x1803a99e0 */       a1 = *(_QWORD *)(v3 + 32);
/* line: 106, address: 0x1803a99e7 */       if ( !a1 )
/* line: 107, address: 0x1803a9a1d */         goto LABEL_23;
/* line: 108, address: 0x1803a99f6 */       v20 = sub_180CA5080(a1, v5, qword_182810FB8);
/* line: 109, address: 0x1803a99fe */       if ( !v20 )
/* line: 110, address: 0x1803a9a1d */         goto LABEL_23;
/* line: 111, address: 0x1803a9a00 */       a1 = *(_QWORD *)(v3 + 32);
/* line: 112, address: 0x1803a9a04 */       v21 = *(_DWORD *)(v20 + 24);
/* line: 113, address: 0x1803a9a0a */       if ( !a1 )
/* line: 114, address: 0x1803a9a1d */         goto LABEL_23;
/* line: 115, address: 0x1803a9a15 */       v22 = sub_180CA5080(a1, v5, qword_182810FB8);
/* line: 116, address: 0x1803a9a1d */       if ( !v22 )
/* line: 117, address: 0x1803a9a1d */         goto LABEL_23;
/* line: 118, address: 0x1803a9a23 */       ++v5;
/* line: 119, address: 0x1803a9a2c */       v18 = v18 + (float)(*(_DWORD *)(v22 + 28) * v21);
/* line: 120 */     }
/* line: 121, address: 0x1803a99e0 */     while ( (int)v5 < v19 );
/* line: 122 */   }
/* line: 123, address: 0x1803a9a35 */   v23 = *(_DWORD *)(v3 + 16) * *(_DWORD *)(v3 + 20);
/* line: 124, address: 0x1803a9a4b */   *(_DWORD *)(v14 + 36) = v6;
/* line: 125, address: 0x1803a9a4f */   *(_DWORD *)(v14 + 40) = v7;
/* line: 126, address: 0x1803a9a53 */   v24 = _mm_cvtsi32_si128(v23);
/* line: 127, address: 0x1803a9a57 */   result = v14;
/* line: 128, address: 0x1803a9a61 */   *(float *)(v14 + 32) = v18 / _mm_cvtepi32_ps(v24).m128_f32[0];
/* line: 129, address: 0x1803a9a70 */   return result;
/* line: 130 */ }