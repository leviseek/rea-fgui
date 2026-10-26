
longlong FUN_1803a9c00(undefined8 param_1,undefined8 param_2,undefined4 param_3)

{
  longlong lVar1;
  longlong lVar2;
  
  if (DAT_18297ccc6 == '\0') {
    thunk_FUN_1802243f0(&DAT_1827dec48);
    DAT_18297ccc6 = '\x01';
  }
  lVar1 = FUN_1803aa3a0(param_1,param_2,param_3,0);
  if (lVar1 != 0) {
    if (*(int *)(lVar1 + 0x1c) != 0) {
      lVar2 = thunk_FUN_1802b3490(DAT_1827dec48);
      FUN_180304f90(lVar2,0);
      *(undefined4 *)(lVar2 + 0x28) = 0xffffffff;
      *(undefined4 *)(lVar2 + 0x24) = *(undefined4 *)(lVar1 + 0x24);
      *(undefined4 *)(lVar2 + 0x28) = *(undefined4 *)(lVar1 + 0x28);
      *(undefined4 *)(lVar2 + 0x10) = *(undefined4 *)(lVar1 + 0x10);
      *(undefined4 *)(lVar2 + 0x14) = *(undefined4 *)(lVar1 + 0x14);
      *(undefined4 *)(lVar2 + 0x18) = *(undefined4 *)(lVar1 + 0x18);
      *(undefined4 *)(lVar2 + 0x1c) = *(undefined4 *)(lVar1 + 0x1c);
      *(undefined1 *)(lVar2 + 0x20) = *(undefined1 *)(lVar1 + 0x20);
      *(undefined4 *)(lVar2 + 0x2c) = *(undefined4 *)(lVar1 + 0x2c);
      *(undefined4 *)(lVar2 + 0x30) = *(undefined4 *)(lVar1 + 0x30);
      *(undefined1 *)(lVar2 + 0x34) = *(undefined1 *)(lVar1 + 0x34);
      *(undefined1 *)(lVar2 + 0x35) = *(undefined1 *)(lVar1 + 0x35);
      FUN_1803aa050(param_1,lVar2,0);
      return lVar2;
    }
    return 0;
  }
                    /* WARNING: Subroutine does not return */
  FUN_18020e270();
}

