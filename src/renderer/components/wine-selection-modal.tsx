import {
  Button,
  ModalBody,
  ModalContent,
  ModalFooter,
  ModalHeader,
} from "@nextui-org/react";
import { IconCheck, IconTerminal2, IconX } from "@tabler/icons-react";

import SpatialModal from "../components/spatial-modal";
import type { WineRuntimeInfo } from "../hooks/use-app-data";

interface WineSelectionModalProps {
  isOpen: boolean;
  candidates: WineRuntimeInfo[];
  currentWinePath?: string | null;
  onSelect: (candidate: WineRuntimeInfo) => void;
  onClose: () => void;
}

export default function WineSelectionModal({
  isOpen,
  candidates,
  currentWinePath,
  onSelect,
  onClose,
}: WineSelectionModalProps) {
  return (
    <SpatialModal
      className="nier-automata"
      classNames={{
        base: "modal !my-2 max-w-xl",
      }}
      isOpen={isOpen}
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      scrollBehavior="inside"
      size="lg"
      closeButton={
        <Button
          variant="bordered"
          size="sm"
          isIconOnly
          className="top-2 right-2 z-50 absolute"
          style={{ zIndex: "16" }}
          onPress={onClose}
        >
          <IconX size={16} />
        </Button>
      }
      focusKey="wine-selection-modal"
    >
      <ModalContent>
        {() => (
          <>
            <ModalHeader className="flex flex-col gap-1 p-4 pb-2 text-left">
              <span className="font-bold text-base tracking-wider uppercase">
                Select Wine Runtime
              </span>
              <span className="text-xs font-normal opacity-75">
                Multiple Wine runtimes were detected. Please select which runtime you would like to
                use:
              </span>
            </ModalHeader>
            <ModalBody className="flex flex-col gap-2 p-4 pt-1 max-h-[60vh] overflow-y-auto">
              {candidates.map((candidate) => {
                const isSelected = Boolean(
                  candidate.path && currentWinePath && candidate.path === currentWinePath
                );

                return (
                  <button
                    key={candidate.path ?? candidate.label ?? Math.random()}
                    type="button"
                    className={`w-full text-left p-3 border rounded-md transition-all flex flex-col gap-1.5 cursor-pointer ${
                      isSelected
                        ? "border-dark bg-dark/15 ring-1 ring-dark"
                        : "border-dark/20 bg-dark/5 hover:bg-dark/10 hover:border-dark/40"
                    }`}
                    onClick={() => {
                      onSelect(candidate);
                      onClose();
                    }}
                  >
                    <div className="flex items-center justify-between w-full gap-2">
                      <div className="flex items-center gap-2 min-w-0">
                        <IconTerminal2 size={18} className="shrink-0" />
                        <span className="font-bold text-sm truncate">
                          {candidate.label ?? "Wine"}
                        </span>
                        {candidate.source ? (
                          <span className="bg-dark/15 text-dark px-2 py-0.5 rounded-full text-[10px] uppercase font-bold shrink-0">
                            {candidate.source}
                          </span>
                        ) : null}
                      </div>

                      {isSelected ? (
                        <span className="flex items-center gap-1 text-xs font-bold text-dark shrink-0">
                          <IconCheck size={16} /> Active
                        </span>
                      ) : null}
                    </div>

                    {candidate.path ? (
                      <span className="text-[11px] font-mono opacity-70 break-all select-all text-left">
                        {candidate.path}
                      </span>
                    ) : null}
                  </button>
                );
              })}
            </ModalBody>
            <ModalFooter className="p-3 pt-0 flex justify-end">
              <Button size="sm" variant="bordered" className="tab-button-dark" onPress={onClose}>
                Cancel
              </Button>
            </ModalFooter>
          </>
        )}
      </ModalContent>
    </SpatialModal>
  );
}
