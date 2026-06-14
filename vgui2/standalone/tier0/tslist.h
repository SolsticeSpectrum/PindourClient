//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone thread-safe list.
//          In standalone single-threaded mode, this is a simple wrapper.
//
// $NoKeywords: $
//=============================================================================//

#ifndef TSLIST_H
#define TSLIST_H

#include "tier0/platform.h"
#include "tier0/dbg.h"

// Standalone: Simple non-threaded singly-linked list
// Used by VGuiKeyValues for pooled allocation

struct TSLNodeBase_t
{
	TSLNodeBase_t *Next;
};

class CTSSimpleList
{
public:
	CTSSimpleList() : m_pHead( NULL ) {}

	void Push( TSLNodeBase_t *pNode )
	{
		pNode->Next = m_pHead;
		m_pHead = pNode;
	}

	TSLNodeBase_t *Pop()
	{
		if ( !m_pHead )
			return NULL;
		TSLNodeBase_t *pNode = m_pHead;
		m_pHead = m_pHead->Next;
		return pNode;
	}

	TSLNodeBase_t *Detach()
	{
		TSLNodeBase_t *pList = m_pHead;
		m_pHead = NULL;
		return pList;
	}

	int Count()
	{
		int n = 0;
		for ( TSLNodeBase_t *p = m_pHead; p; p = p->Next )
			n++;
		return n;
	}

private:
	TSLNodeBase_t *m_pHead;
};

// Template wrapper matching Source Engine API
template <typename T>
class CTSList
{
public:
	struct Node_t : public TSLNodeBase_t
	{
		T elem;
	};

	CTSList() {}

	void Push( Node_t *pNode )
	{
		m_list.Push( pNode );
	}

	Node_t *Pop()
	{
		return (Node_t *)m_list.Pop();
	}

	Node_t *Detach()
	{
		return (Node_t *)m_list.Detach();
	}

	int Count()
	{
		return m_list.Count();
	}

private:
	CTSSimpleList m_list;
};

#endif // TSLIST_H
