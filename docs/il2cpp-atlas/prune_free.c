
void FUN_1803aa1b0(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  int iVar6;
  
  if (DAT_18297ccd4 == '\0') {
    thunk_FUN_1802243f0(&DAT_182810e08);
    thunk_FUN_1802243f0(&DAT_182810f28);
    thunk_FUN_1802243f0(&DAT_182810fb8);
    DAT_18297ccd4 = '\x01';
  }
  if (*(longlong *)(param_1 + 0x28) == 0) {
LAB_1803aa391:
                    /* WARNING: Subroutine does not return */
    FUN_18020e270();
  }
  iVar3 = *(int *)(*(longlong *)(param_1 + 0x28) + 0x18);
  iVar6 = 0;
  if (0 < iVar3) {
    do {
      iVar4 = iVar6 + 1;
      if (iVar6 + 1 < iVar3) {
        do {
          if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa391;
          lVar1 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar6,DAT_182810fb8);
          if (((*(longlong *)(param_1 + 0x28) == 0) ||
              (lVar2 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar4,DAT_182810fb8), lVar1 == 0)
              ) || (lVar2 == 0)) goto LAB_1803aa391;
          if (((*(int *)(lVar1 + 0x10) < *(int *)(lVar2 + 0x10)) ||
              (*(int *)(lVar1 + 0x14) < *(int *)(lVar2 + 0x14))) ||
             (*(int *)(lVar2 + 0x18) + *(int *)(lVar2 + 0x10) <
              *(int *)(lVar1 + 0x18) + *(int *)(lVar1 + 0x10))) {
            lVar5 = *(longlong *)(param_1 + 0x28);
          }
          else {
            lVar5 = *(longlong *)(param_1 + 0x28);
            if (*(int *)(lVar1 + 0x1c) + *(int *)(lVar1 + 0x14) <=
                *(int *)(lVar2 + 0x1c) + *(int *)(lVar2 + 0x14)) {
              if (lVar5 == 0) goto LAB_1803aa391;
              FUN_180c9be30(lVar5,iVar6,DAT_182810e08);
              iVar3 = iVar3 + -1;
              break;
            }
          }
          if (lVar5 == 0) goto LAB_1803aa391;
          lVar1 = FUN_180ca5080(lVar5,iVar4,DAT_182810fb8);
          if (((*(longlong *)(param_1 + 0x28) == 0) ||
              (lVar2 = FUN_180ca5080(*(longlong *)(param_1 + 0x28),iVar6,DAT_182810fb8), lVar1 == 0)
              ) || (lVar2 == 0)) goto LAB_1803aa391;
          if ((((*(int *)(lVar2 + 0x10) <= *(int *)(lVar1 + 0x10)) &&
               (*(int *)(lVar2 + 0x14) <= *(int *)(lVar1 + 0x14))) &&
              (*(int *)(lVar1 + 0x18) + *(int *)(lVar1 + 0x10) <=
               *(int *)(lVar2 + 0x18) + *(int *)(lVar2 + 0x10))) &&
             (*(int *)(lVar1 + 0x1c) + *(int *)(lVar1 + 0x14) <=
              *(int *)(lVar2 + 0x1c) + *(int *)(lVar2 + 0x14))) {
            if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa391;
            FUN_180c9be30(*(longlong *)(param_1 + 0x28),iVar4,DAT_182810e08);
            iVar3 = iVar3 + -1;
          }
          iVar4 = iVar4 + 1;
        } while (iVar4 < iVar3);
      }
      iVar6 = iVar6 + 1;
    } while (iVar6 < iVar3);
  }
  return;
}

