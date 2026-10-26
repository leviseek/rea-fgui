
int FUN_1803a8c30(longlong param_1,int param_2,int param_3,int param_4,int param_5)

{
  int iVar1;
  int iVar2;
  longlong lVar3;
  int iVar4;
  int iVar5;
  
  if (DAT_18297ccd1 == '\0') {
    thunk_FUN_1802243f0(&DAT_182810f28);
    thunk_FUN_1802243f0(&DAT_182810fb8);
    DAT_18297ccd1 = '\x01';
  }
  if ((param_2 == 0) || (iVar5 = 0, param_2 + param_4 == *(int *)(param_1 + 0x10))) {
    iVar5 = param_5;
  }
  if ((param_3 == 0) || (param_3 + param_5 == *(int *)(param_1 + 0x14))) {
    iVar5 = iVar5 + param_4;
  }
  if (*(longlong *)(param_1 + 0x20) == 0) {
LAB_1803a8d9e:
                    /* WARNING: Subroutine does not return */
    FUN_18020e270();
  }
  iVar1 = *(int *)(*(longlong *)(param_1 + 0x20) + 0x18);
  iVar4 = 0;
  if (0 < iVar1) {
    do {
      if ((*(longlong *)(param_1 + 0x20) == 0) ||
         (lVar3 = FUN_180ca5080(*(longlong *)(param_1 + 0x20),iVar4,DAT_182810fb8), lVar3 == 0))
      goto LAB_1803a8d9e;
      if ((*(int *)(lVar3 + 0x10) == param_2 + param_4) ||
         (*(int *)(lVar3 + 0x18) + *(int *)(lVar3 + 0x10) == param_2)) {
        iVar2 = FUN_1803a8ba0(param_1,*(undefined4 *)(lVar3 + 0x14),
                              *(int *)(lVar3 + 0x1c) + *(int *)(lVar3 + 0x14),param_3,
                              param_3 + param_5,0);
        iVar5 = iVar5 + iVar2;
      }
      if ((*(int *)(lVar3 + 0x14) == param_3 + param_5) ||
         (*(int *)(lVar3 + 0x1c) + *(int *)(lVar3 + 0x14) == param_3)) {
        iVar2 = FUN_1803a8ba0(param_1,*(undefined4 *)(lVar3 + 0x10),
                              *(int *)(lVar3 + 0x18) + *(int *)(lVar3 + 0x10),param_2,
                              param_2 + param_4,0);
        iVar5 = iVar5 + iVar2;
      }
      iVar4 = iVar4 + 1;
    } while (iVar4 < iVar1);
  }
  return iVar5;
}

