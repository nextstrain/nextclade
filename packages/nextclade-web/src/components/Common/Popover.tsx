import React, { PropsWithChildren } from 'react'
import styled from 'styled-components'
import {
  useFloating,
  FloatingPortal,
  autoUpdate,
  flip,
  offset,
  shift,
  size as fitToAvailableSize,
} from '@floating-ui/react'
import type { MiddlewareState, UseInteractionsReturn } from '@floating-ui/react'
import { useToggle } from 'src/hooks/useToggle'
import { VIEWPORT_PADDING } from 'src/helpers/viewport'

/**
 * Return the open state and the floating position of a popover anchored below a control.
 * The caller adds the interactions that open and close it (click, focus, dismiss, role).
 */
export function useAnchoredPopover() {
  const { state: isOpen, toggle, setState: setIsOpen } = useToggle(false)
  const { refs, context, floatingStyles } = useFloating({
    open: isOpen,
    onOpenChange: setIsOpen,
    placement: 'bottom',
    whileElementsMounted: autoUpdate,
    middleware: [
      offset(4),
      flip({ padding: VIEWPORT_PADDING }),
      shift({ padding: VIEWPORT_PADDING }),
      fitToAvailableSize({ padding: VIEWPORT_PADDING, apply: applyAvailableSize }),
    ],
  })
  return { isOpen, toggle, refs, context, floatingStyles }
}

export type AnchoredPopover = ReturnType<typeof useAnchoredPopover>

export interface PopoverFloatingProps {
  popover: AnchoredPopover
  getFloatingProps: UseInteractionsReturn['getFloatingProps']
  /** Accessible name of the popover, for a popover with the dialog role */
  label?: string
}

/** Render the popover content in a portal, at the position that `useAnchoredPopover` computes, while it is open */
export function PopoverFloating({
  popover,
  getFloatingProps,
  label,
  children,
}: PropsWithChildren<PopoverFloatingProps>) {
  if (!popover.isOpen) {
    return null
  }
  return (
    <FloatingPortal>
      <Floating
        ref={popover.refs.setFloating}
        style={popover.floatingStyles}
        aria-label={label}
        {...getFloatingProps()}
      >
        {children}
      </Floating>
    </FloatingPortal>
  )
}

/** Card of a popover, which shrinks to fit into the space between the anchor and the viewport edges */
export const PopoverCard = styled.div`
  overflow-y: auto;
  box-shadow: 1px 1px 10px 5px #0005;
  border-radius: 5px;
  height: 100%;
  background-color: ${(props) => props.theme.bodyBg};
  max-height: min(80vh, var(--available-height, 80vh));
  max-width: var(--available-width, 80vw);
`

/** Expose the space left between the popup and the viewport edges, so that the card shrinks to fit into it */
function applyAvailableSize({ availableWidth, availableHeight, elements }: MiddlewareState & AvailableSize) {
  elements.floating.style.setProperty('--available-width', `${availableWidth}px`)
  elements.floating.style.setProperty('--available-height', `${availableHeight}px`)
}

interface AvailableSize {
  availableWidth: number
  availableHeight: number
}

const Floating = styled.div`
  z-index: 1005;
`
