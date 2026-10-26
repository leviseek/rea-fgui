/* line: 0, address: 0x18055f3d0 */ // local variable allocation has failed, the output may be wrong!
/* line: 1 */ __int64 __fastcall sub_18055F3D0(
/* line: 2 */         __int64 a1,
/* line: 3 */         __int64 a2,
/* line: 4 */         __int64 a3,
/* line: 5 */         __int64 a4,
/* line: 6 */         __int64 a5,
/* line: 7 */         __int64 a6,
/* line: 8 */         __int64 a7,
/* line: 9 */         __int64 a8,
/* line: 10 */         __int64 a9,
/* line: 11 */         __int64 a10,
/* line: 12 */         __int64 a11,
/* line: 13 */         __int64 a12,
/* line: 14 */         __int64 a13,
/* line: 15 */         __int64 a14)
/* line: 16 */ {
/* line: 17 */   __int64 v15; // rax
/* line: 18 */   __int64 v17; // [rsp+A8h] [rbp+20h] BYREF
/* line: 19 */ 
/* line: 20, address: 0x18055f3e3 */   if ( !byte_18297D719 )
/* line: 21 */   {
/* line: 22, address: 0x18055f3ec */     sub_18020DF90(&qword_1827E1560);
/* line: 23, address: 0x18055f3f8 */     sub_18020DF90(&qword_1827EBFE0);
/* line: 24, address: 0x18055f3fd */     byte_18297D719 = 1;
/* line: 25 */   }
/* line: 26, address: 0x18055f40e */   *(_OWORD *)&a8 = 0i64;
/* line: 27, address: 0x18055f413 */   *(_OWORD *)&a10 = 0i64;
/* line: 28, address: 0x18055f418 */   *(_OWORD *)&a12 = 0i64;
/* line: 29, address: 0x18055f41d */   *(_OWORD *)&a14 = 0i64;
/* line: 30, address: 0x18055f422 */   if ( !*(_DWORD *)(qword_1827EBFE0 + 224) )
/* line: 31, address: 0x18055f42b */     il2cpp_runtime_class_init(qword_1827EBFE0);
/* line: 32, address: 0x18055f437 */   v15 = sub_180EBB120(&v17, 0i64);
/* line: 33, address: 0x18055f446 */   *(_OWORD *)&a9 = *(_OWORD *)v15;
/* line: 34, address: 0x18055f450 */   a11 = *(_QWORD *)(v15 + 16);
/* line: 35, address: 0x18055f456 */   sub_18020D3E0(&a9, 0i64);
/* line: 36, address: 0x18055f45e */   a12 = a1;
/* line: 37, address: 0x18055f468 */   sub_18020D3E0(&a12, a1);
/* line: 38, address: 0x18055f47e */   LODWORD(a8) = -1;
/* line: 39, address: 0x18055f486 */   sub_1807239D0(&a9, &a8, qword_1827E1560);
/* line: 40, address: 0x18055f497 */   return sub_181147DF0(&a9, 0i64);
/* line: 41 */ }