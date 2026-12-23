import { sampleTree, type TreeNode } from '@/features/explorer/data'

const allNodes = (nodes: TreeNode[]): TreeNode[] =>
  nodes.flatMap((node) => [node, ...allNodes(node.children ?? [])])

const NODES = allNodes(sampleTree)

export const FILES = NODES.filter(({ dir }) => !dir)

export const FOLDER_PATHS = NODES.filter(({ dir }) => dir).map(({ path }) => path)

export const childrenOf = (folder: string | null) =>
  folder === null ? sampleTree : (NODES.find(({ path }) => path === folder)?.children ?? [])

export const parentOf = (path: string) => path.split('/').slice(0, -1).join('/') || null
