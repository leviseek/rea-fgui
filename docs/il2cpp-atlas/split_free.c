
undefined8 FUN_1803aa730(longlong param_1,longlong param_2,longlong param_3)

{
  longlong lVar1;
  
  if (DAT_18297ccd3 == '\0') {
    thunk_FUN_1802243f0(&DAT_182810bb8);
    DAT_18297ccd3 = '\x01';
  }
  if ((param_3 == 0) || (param_2 == 0)) goto LAB_1803aa925;
  if ((*(int *)(param_2 + 0x18) + *(int *)(param_2 + 0x10) <= *(int *)(param_3 + 0x10)) ||
     (((*(int *)(param_3 + 0x18) + *(int *)(param_3 + 0x10) <= *(int *)(param_2 + 0x10) ||
       (*(int *)(param_2 + 0x1c) + *(int *)(param_2 + 0x14) <= *(int *)(param_3 + 0x14))) ||
      (*(int *)(param_3 + 0x1c) + *(int *)(param_3 + 0x14) <= *(int *)(param_2 + 0x14))))) {
    return 0;
  }
  if (*(int *)(param_2 + 0x14) < *(int *)(param_3 + 0x14)) {
    lVar1 = FUN_1803abf00(param_2,0);
    if (lVar1 == 0) goto LAB_1803aa925;
    *(int *)(lVar1 + 0x1c) = *(int *)(param_3 + 0x14) - *(int *)(lVar1 + 0x14);
    if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa925;
    FUN_180002f30(*(longlong *)(param_1 + 0x28),lVar1,DAT_182810bb8);
  }
  if (*(int *)(param_3 + 0x1c) + *(int *)(param_3 + 0x14) <
      *(int *)(param_2 + 0x1c) + *(int *)(param_2 + 0x14)) {
    lVar1 = FUN_1803abf00(param_2,0);
    if (lVar1 == 0) goto LAB_1803aa925;
    *(int *)(lVar1 + 0x14) = *(int *)(param_3 + 0x1c) + *(int *)(param_3 + 0x14);
    *(int *)(lVar1 + 0x1c) =
         ((*(int *)(param_2 + 0x1c) - *(int *)(param_3 + 0x1c)) - *(int *)(param_3 + 0x14)) +
         *(int *)(param_2 + 0x14);
    if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa925;
    FUN_180002f30(*(longlong *)(param_1 + 0x28),lVar1,DAT_182810bb8);
  }
  if ((*(int *)(param_3 + 0x14) < *(int *)(param_2 + 0x1c) + *(int *)(param_2 + 0x14)) &&
     (*(int *)(param_2 + 0x14) < *(int *)(param_3 + 0x1c) + *(int *)(param_3 + 0x14))) {
    if ((*(int *)(param_2 + 0x10) < *(int *)(param_3 + 0x10)) &&
       (*(int *)(param_3 + 0x10) < *(int *)(param_2 + 0x18) + *(int *)(param_2 + 0x10))) {
      lVar1 = FUN_1803abf00(param_2,0);
      if (lVar1 == 0) goto LAB_1803aa925;
      *(int *)(lVar1 + 0x18) = *(int *)(param_3 + 0x10) - *(int *)(lVar1 + 0x10);
      if (*(longlong *)(param_1 + 0x28) == 0) goto LAB_1803aa925;
      FUN_180002f30(*(longlong *)(param_1 + 0x28),lVar1,DAT_182810bb8);
    }
    if (*(int *)(param_3 + 0x18) + *(int *)(param_3 + 0x10) <
        *(int *)(param_2 + 0x18) + *(int *)(param_2 + 0x10)) {
      lVar1 = FUN_1803abf00(param_2,0);
      if (lVar1 != 0) {
        *(int *)(lVar1 + 0x10) = *(int *)(param_3 + 0x18) + *(int *)(param_3 + 0x10);
        *(int *)(lVar1 + 0x18) =
             ((*(int *)(param_2 + 0x18) - *(int *)(param_3 + 0x18)) - *(int *)(param_3 + 0x10)) +
             *(int *)(param_2 + 0x10);
        if (*(longlong *)(param_1 + 0x28) != 0) {
          FUN_180002f30(*(longlong *)(param_1 + 0x28),lVar1,DAT_182810bb8);
          return 1;
        }
      }
LAB_1803aa925:
                    /* WARNING: Subroutine does not return */
      FUN_18020e270();
    }
  }
  return 1;
}

